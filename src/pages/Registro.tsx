import { GestisciCategorie } from "@/components/categorie/GestisciCategorie";

export function PaginaRegistro() {
  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <h1 className="text-2xl font-semibold tracking-tight">Registro</h1>
        <GestisciCategorie />
      </div>
      <div className="rounded-xl border px-4 py-12 text-center text-muted-foreground">
        <p className="font-medium text-foreground">Nessun movimento registrato</p>
        <p className="mt-1">L'inserimento dei movimenti arriverà a breve.</p>
      </div>
    </div>
  );
}
