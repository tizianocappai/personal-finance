// Stato aperto/chiuso della modale Impostazioni, condiviso da tutti gli
// ingressi (pulsante del Registro, menu nativo ⌘,). La modale è montata una
// volta in `App`, quindi si apre da qualunque pagina.
import { useSyncExternalStore } from "react";

let aperte = false;
const ascoltatori = new Set<() => void>();

function imposta(valore: boolean) {
  if (aperte === valore) return;
  aperte = valore;
  for (const ascoltatore of ascoltatori) ascoltatore();
}

function iscrivi(ascoltatore: () => void) {
  ascoltatori.add(ascoltatore);
  return () => ascoltatori.delete(ascoltatore);
}

/** Se la modale Impostazioni è aperta (letto da `Impostazioni`). */
export function useImpostazioniAperte(): boolean {
  return useSyncExternalStore(iscrivi, () => aperte);
}

/** Apre la modale Impostazioni, sempre sul tab «Categorie». */
export function apriImpostazioni(): void {
  imposta(true);
}

export function chiudiImpostazioni(): void {
  imposta(false);
}
