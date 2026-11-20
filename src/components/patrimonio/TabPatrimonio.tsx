import { useEffect, useState } from "react";

import type { CategoriaPatrimoniale } from "@/bindings/CategoriaPatrimoniale";
import { AggiungiCategoriaPatrimoniale } from "@/components/patrimonio/AggiungiCategoriaPatrimoniale";
import { RigaCategoriaPatrimoniale } from "@/components/patrimonio/RigaCategoriaPatrimoniale";
import { Button } from "@/components/ui/button";
import { LATI, NOMI_LATO } from "@/lib/patrimonio";
import { useCategoriePatrimoniali } from "@/lib/query";

/**
 * Tab «Patrimonio» delle Impostazioni: aggiunta e Categorie patrimoniali
 * divise per lato. `onFormRiga` segnala alla modale se una riga ha la
 * rinomina aperta, così Esc chiude solo quella.
 */
export function TabPatrimonio({ onFormRiga }: { onFormRiga: (aperto: boolean) => void }) {
  // Una riga alla volta in rinomina. Lo stato vive qui: chiudere la modale o
  // cambiare tab smonta il pannello e chiude il form.
  const [inRinomina, setInRinomina] = useState<number | null>(null);
  useEffect(() => {
    onFormRiga(inRinomina !== null);
    return () => onFormRiga(false);
  }, [inRinomina, onFormRiga]);

  return (
    <div className="flex flex-col gap-4">
      <p className="text-muted-foreground">
        Le Categorie patrimoniali raggruppano le voci del Patrimonio. Ognuna appartiene alle Attività o alle
        Passività, e il lato non cambia dopo la creazione. Una Categoria con voci non si elimina: archiviala quando
        tutte le sue voci sono chiuse.
      </p>
      <AggiungiCategoriaPatrimoniale />
      <ElencoCategoriePatrimoniali inRinomina={inRinomina} onRinomina={setInRinomina} />
    </div>
  );
}

type PropsElenco = {
  inRinomina: number | null;
  onRinomina: (id: number | null) => void;
};

function ElencoCategoriePatrimoniali({ inRinomina, onRinomina }: PropsElenco) {
  const { data: categorie, isPending, error, refetch } = useCategoriePatrimoniali();

  if (isPending) {
    return (
      <p role="status" className="py-8 text-center text-muted-foreground">
        Caricamento delle categorie patrimoniali…
      </p>
    );
  }
  if (error) {
    return (
      <div role="alert" className="flex flex-col items-center gap-3 py-8 text-center">
        <p>Impossibile caricare le categorie patrimoniali: {error.message}</p>
        <Button variant="outline" size="sm" onClick={() => refetch()}>
          Riprova
        </Button>
      </div>
    );
  }

  return (
    <div className="grid gap-6 sm:grid-cols-2">
      {LATI.map((lato) => (
        <ColonnaLato
          key={lato}
          id={`categorie-patrimoniali-${lato}`}
          titolo={NOMI_LATO[lato]}
          categorie={categorie.filter((c) => c.lato === lato)}
          inRinomina={inRinomina}
          onRinomina={onRinomina}
        />
      ))}
    </div>
  );
}

function ColonnaLato({
  id,
  titolo,
  categorie,
  inRinomina,
  onRinomina,
}: PropsElenco & { id: string; titolo: string; categorie: CategoriaPatrimoniale[] }) {
  return (
    <section aria-labelledby={id}>
      <h3 id={id} className="mb-1.5 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
        {titolo}
      </h3>
      {categorie.length === 0 ? (
        <p className="py-2 text-muted-foreground">Nessuna categoria patrimoniale.</p>
      ) : (
        <ul className="divide-y border-y">
          {categorie.map((categoria) => (
            <RigaCategoriaPatrimoniale
              key={categoria.id}
              categoria={categoria}
              inRinomina={inRinomina === categoria.id}
              onRinomina={() => onRinomina(categoria.id)}
              onFine={() => onRinomina(null)}
            />
          ))}
        </ul>
      )}
    </section>
  );
}
