import { useEffect, useState } from "react";

import type { Categoria } from "@/bindings/Categoria";
import type { Tipo } from "@/bindings/Tipo";
import { AggiungiCategoria } from "@/components/categorie/AggiungiCategoria";
import { RigaCategoria, type AzioneRiga } from "@/components/categorie/RigaCategoria";
import { Button } from "@/components/ui/button";
import { useCategorie } from "@/lib/query";

const colonne: { tipo: Tipo; titolo: string }[] = [
  { tipo: "entrata", titolo: "Entrate" },
  { tipo: "uscita", titolo: "Uscite" },
];

/**
 * Tab «Categorie» delle Impostazioni: aggiunta e Categorie divise per Tipo.
 * `onFormRiga` segnala alla modale se una riga ha un form aperto (rinomina o
 * riassegnazione), così Esc chiude solo quello.
 */
export function TabCategorie({ onFormRiga }: { onFormRiga: (aperto: boolean) => void }) {
  // Una riga alla volta ha un form aperto. Lo stato vive qui: chiudere la
  // modale o cambiare tab smonta il pannello e chiude il form.
  const [inModifica, setInModifica] = useState<InModifica>(null);
  useEffect(() => {
    onFormRiga(inModifica !== null);
    return () => onFormRiga(false);
  }, [inModifica, onFormRiga]);

  return (
    <div className="flex flex-col gap-4">
      <p className="text-muted-foreground">
        Ogni Categoria appartiene a un solo Tipo, che non cambia dopo la creazione. Una Categoria con movimenti
        non si elimina: archiviala, oppure riassegna prima i suoi movimenti.
      </p>
      <AggiungiCategoria />
      <ElencoCategorie inModifica={inModifica} onModifica={setInModifica} />
    </div>
  );
}

type InModifica = { id: number; azione: AzioneRiga } | null;

type PropsElenco = {
  inModifica: InModifica;
  onModifica: (inModifica: InModifica) => void;
};

function ElencoCategorie({ inModifica, onModifica }: PropsElenco) {
  const { data: categorie, isPending, error, refetch } = useCategorie();

  if (isPending) {
    return (
      <p role="status" className="py-8 text-center text-muted-foreground">
        Caricamento delle categorie…
      </p>
    );
  }
  if (error) {
    return (
      <div role="alert" className="flex flex-col items-center gap-3 py-8 text-center">
        <p>Impossibile caricare le categorie: {error.message}</p>
        <Button variant="outline" size="sm" onClick={() => refetch()}>
          Riprova
        </Button>
      </div>
    );
  }

  return (
    <div className="grid gap-6 sm:grid-cols-2">
      {colonne.map(({ tipo, titolo }) => (
        <ColonnaTipo
          key={tipo}
          titolo={titolo}
          categorie={categorie.filter((c) => c.tipo === tipo)}
          inModifica={inModifica}
          onModifica={onModifica}
        />
      ))}
    </div>
  );
}

function ColonnaTipo({ titolo, categorie, inModifica, onModifica }: PropsElenco & { titolo: string; categorie: Categoria[] }) {
  const idTitolo = `categorie-${titolo.toLowerCase()}`;
  return (
    <section aria-labelledby={idTitolo}>
      <h3 id={idTitolo} className="mb-1.5 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
        {titolo}
      </h3>
      {categorie.length === 0 ? (
        <p className="py-2 text-muted-foreground">Nessuna categoria.</p>
      ) : (
        <ul className="divide-y border-y">
          {categorie.map((categoria) => (
            <RigaCategoria
              key={categoria.id}
              categoria={categoria}
              inModifica={inModifica?.id === categoria.id ? inModifica.azione : null}
              onAzione={(azione) => onModifica({ id: categoria.id, azione })}
              onFine={() => onModifica(null)}
            />
          ))}
        </ul>
      )}
    </section>
  );
}
