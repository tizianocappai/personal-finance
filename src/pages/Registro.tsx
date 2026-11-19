import { GestisciCategorie } from "@/components/categorie/GestisciCategorie";
import { NuovoMovimento } from "@/components/movimenti/NuovoMovimento";
import { TabellaMovimenti } from "@/components/movimenti/TabellaMovimenti";
import { Button } from "@/components/ui/button";
import { useCategorie, useMovimenti } from "@/lib/query";

export function PaginaRegistro() {
  const categorie = useCategorie();

  return (
    <div className="flex flex-col gap-6">
      <h1 className="sr-only">Registro</h1>
      <NuovoMovimento categorie={categorie.data ?? []} />
      <div className="flex flex-col gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <GestisciCategorie />
        </div>
        <ElencoMovimenti />
      </div>
    </div>
  );
}

function ElencoMovimenti() {
  const movimenti = useMovimenti();
  const categorie = useCategorie();

  if (movimenti.isPending || categorie.isPending) {
    return (
      <p role="status" className="py-12 text-center text-muted-foreground">
        Caricamento dei movimenti…
      </p>
    );
  }
  if (movimenti.isError || categorie.isError) {
    return (
      <div role="alert" className="flex flex-col items-center gap-3 py-12 text-center">
        <p>Impossibile caricare i movimenti: {(movimenti.error ?? categorie.error)?.message}</p>
        <Button
          variant="outline"
          size="sm"
          onClick={() => {
            void movimenti.refetch();
            void categorie.refetch();
          }}
        >
          Riprova
        </Button>
      </div>
    );
  }
  if (movimenti.data.length === 0) {
    return (
      <div className="rounded-xl border px-4 py-12 text-center text-muted-foreground">
        <p className="font-medium text-foreground">Nessun movimento registrato</p>
        <p className="mt-1">Registra il primo con il form qui sopra.</p>
      </div>
    );
  }
  return <TabellaMovimenti movimenti={movimenti.data} categorie={categorie.data} />;
}
