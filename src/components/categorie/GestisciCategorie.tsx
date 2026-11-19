import { useEffect, useRef, useState } from "react";

import type { Categoria } from "@/bindings/Categoria";
import type { Tipo } from "@/bindings/Tipo";
import { AggiungiCategoria } from "@/components/categorie/AggiungiCategoria";
import { RigaCategoria, type AzioneRiga } from "@/components/categorie/RigaCategoria";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { useCategorie } from "@/lib/query";

const colonne: { tipo: Tipo; titolo: string }[] = [
  { tipo: "entrata", titolo: "Entrate" },
  { tipo: "uscita", titolo: "Uscite" },
];

/** Bottone «Gestisci categorie…» + dialog con le Categorie divise per Tipo. */
export function GestisciCategorie() {
  const [aperto, setAperto] = useState(false);
  // Riga con un form aperto (rinomina o riassegnazione, una alla volta). Il ref
  // è letto da `onOpenChange` durante lo stesso evento Esc che chiude il form,
  // prima del re-render.
  const [inModifica, setInModifica] = useState<InModifica>(null);
  const formAperto = useRef(false);
  useEffect(() => {
    formAperto.current = inModifica !== null;
  }, [inModifica]);

  return (
    <Dialog
      open={aperto}
      onOpenChange={(open, dettagli) => {
        // Esc in un form di riga annulla solo quello, non chiude il dialog.
        if (!open && dettagli.reason === "escape-key" && formAperto.current) {
          dettagli.cancel();
          return;
        }
        setAperto(open);
        if (!open) setInModifica(null);
      }}
    >
      <DialogTrigger render={<Button variant="outline" size="sm" />}>Gestisci categorie…</DialogTrigger>
      <DialogContent className="max-h-[calc(100dvh-2rem)] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Categorie</DialogTitle>
          <DialogDescription>
            Ogni Categoria appartiene a un solo Tipo, che non cambia dopo la creazione. Una Categoria con
            movimenti non si elimina: archiviala, oppure riassegna prima i suoi movimenti.
          </DialogDescription>
        </DialogHeader>
        <AggiungiCategoria />
        <ElencoCategorie inModifica={inModifica} onModifica={setInModifica} />
      </DialogContent>
    </Dialog>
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
