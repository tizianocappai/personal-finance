import type { Categoria } from "@/bindings/Categoria";
import type { Tipo } from "@/bindings/Tipo";
import { Badge } from "@/components/ui/badge";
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
  return (
    <Dialog>
      <DialogTrigger render={<Button variant="outline" size="sm" />}>Gestisci categorie…</DialogTrigger>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Categorie</DialogTitle>
          <DialogDescription>Ogni Categoria appartiene a un solo Tipo: Entrata o Uscita.</DialogDescription>
        </DialogHeader>
        <ElencoCategorie />
      </DialogContent>
    </Dialog>
  );
}

function ElencoCategorie() {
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
        <ColonnaTipo key={tipo} titolo={titolo} categorie={categorie.filter((c) => c.tipo === tipo)} />
      ))}
    </div>
  );
}

function ColonnaTipo({ titolo, categorie }: { titolo: string; categorie: Categoria[] }) {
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
            <li key={categoria.id} className="flex min-h-10 items-center gap-2 py-1.5">
              <span className={categoria.archiviata ? "text-muted-foreground" : undefined}>{categoria.nome}</span>
              {categoria.archiviata && <Badge variant="secondary">Archiviata</Badge>}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
