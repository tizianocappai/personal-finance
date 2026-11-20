import { formattaNumero } from "@/lib/formato";
import { type Destinazione, type NomiRiepilogo, etichettaDestinazione, useApriNelRegistro } from "@/lib/riepilogo";
import { cn } from "@/lib/utils";

/**
 * Importo di Entrate o Uscite: cliccandolo si apre il Registro filtrato sulla
 * cella. Zero si mostra come «—» e non è cliccabile.
 */
export function ImportoCliccabile({
  centesimi,
  destinazione,
  nomi,
  className,
}: {
  centesimi: number;
  destinazione: Destinazione;
  nomi: NomiRiepilogo;
  className?: string;
}) {
  const apri = useApriNelRegistro();
  if (centesimi === 0) return <Trattino />;

  const etichetta = etichettaDestinazione(destinazione, nomi);
  const testo = formattaNumero(centesimi);
  return (
    <button
      type="button"
      title={`Apri nel Registro: ${etichetta}`}
      aria-label={`${testo}, apri nel Registro: ${etichetta}`}
      onClick={() => apri(destinazione, etichetta)}
      className={cn(
        "-mx-1 cursor-pointer rounded-sm px-1 tabular-nums underline-offset-4 outline-none hover:underline",
        "focus-visible:ring-3 focus-visible:ring-ring/50",
        className,
      )}
    >
      {testo}
    </button>
  );
}

/** Cella senza importi. */
export function Trattino() {
  return (
    <>
      <span aria-hidden="true" className="text-muted-foreground">
        —
      </span>
      <span className="sr-only">nessun importo</span>
    </>
  );
}
