export function PaginaRiepilogoAnnuale() {
  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Riepilogo annuale</h1>
      <div className="rounded-xl border px-4 py-12 text-center text-muted-foreground">
        <p className="font-medium text-foreground">Riepilogo non ancora disponibile</p>
        <p className="mt-1">Qui vedrai, mese per mese, le Entrate e le Uscite per Categoria.</p>
      </div>
    </div>
  );
}
