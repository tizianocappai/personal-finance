import type { Variazione } from "@/bindings/Variazione";
import { coloreSaldo, formattaNumeroConSegno, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { cn } from "@/lib/utils";

/**
 * «+1.000,00 € (+10,0%)»: delta e, se c'è, percentuale di una Variazione, col
 * colore del segno (`invertiColore` per le Passività: debito che cresce in
 * rosso). Senza `valuta` niente «€» («+1.000,00 (+10,0%)»), per le tabelle
 * con la nota «Importi in €». La parzialità la mostra chi la usa.
 */
export function ImportoVariazione({
  variazione,
  invertiColore = false,
  valuta = true,
  className,
}: {
  variazione: Variazione;
  invertiColore?: boolean;
  valuta?: boolean;
  className?: string;
}) {
  const { delta, perMille } = variazione;
  return (
    <span className={cn(coloreSaldo(invertiColore ? -delta : delta), className)}>
      {valuta ? formattaSaldo(delta) : formattaNumeroConSegno(delta)}
      {perMille !== null && ` (${formattaPerMilleConSegno(perMille)})`}
    </span>
  );
}
