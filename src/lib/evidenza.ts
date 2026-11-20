// Movimento appena aggiunto o modificato da evidenziare nel Registro: lo
// imposta il form che salva, lo legge la tabella (sono componenti fratelli).
import { useSyncExternalStore } from "react";

let evidenziato: number | null = null;
const ascoltatori = new Set<() => void>();

function imposta(valore: number | null) {
  if (evidenziato === valore) return;
  evidenziato = valore;
  for (const ascoltatore of ascoltatori) ascoltatore();
}

function iscrivi(ascoltatore: () => void) {
  ascoltatori.add(ascoltatore);
  return () => ascoltatori.delete(ascoltatore);
}

/** Id del Movimento da evidenziare, o `null`. */
export function useMovimentoEvidenziato(): number | null {
  return useSyncExternalStore(iscrivi, () => evidenziato);
}

export function evidenziaMovimento(id: number): void {
  imposta(id);
}

/** A fine animazione: così lo stesso Movimento si può evidenziare di nuovo. */
export function fineEvidenza(): void {
  imposta(null);
}
