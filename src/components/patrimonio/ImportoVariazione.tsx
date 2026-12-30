import type { Variazione } from "@/bindings/Variazione";
import { coloreSaldo, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { cn } from "@/lib/utils";

/**
 * «+1.000,00 € (+10,0%)»: delta e, se c'è, percentuale di una Variazione, col
 * colore del segno (`invertiColore` per le Passività: debito che cresce in
 * rosso). La parzialità la mostra chi la usa.
 */
export function ImportoVariazione({
  variazione,
  invertiColore = false,
  className,
}: {
  variazione: Variazione;
  invertiColore?: boolean;
  className?: string;
}) {
  const { delta, perMille } = variazione;
  return (
    <span className={cn(coloreSaldo(invertiColore ? -delta : delta), className)}>
      {formattaSaldo(delta)}
      {perMille !== null && ` (${formattaPerMilleConSegno(perMille)})`}
    </span>
  );
}
