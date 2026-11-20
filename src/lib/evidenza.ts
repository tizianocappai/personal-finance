// Elemento appena salvato da evidenziare brevemente: lo imposta chi salva, lo
// legge la tabella (spesso componenti fratelli). L'elemento evidenziato porta
// `data-evidenziato` con l'animazione `evidenzia-riga` (`src/index.css`) e, a
// fine animazione, chiama la `fine` del suo canale. Un canale per tabella:
// Movimento del Registro, cella di un Valore del Patrimonio.
import { useSyncExternalStore } from "react";

function creaEvidenza<T>() {
  let evidenziato: T | null = null;
  const ascoltatori = new Set<() => void>();

  function imposta(valore: T | null) {
    if (evidenziato === valore) return;
    evidenziato = valore;
    for (const ascoltatore of ascoltatori) ascoltatore();
  }

  function iscrivi(ascoltatore: () => void) {
    ascoltatori.add(ascoltatore);
    return () => ascoltatori.delete(ascoltatore);
  }

  return {
    /** L'elemento da evidenziare, o `null`. */
    useEvidenziato: () => useSyncExternalStore(iscrivi, () => evidenziato),
    /** `valore` è l'elemento evidenziato? Ridisegna solo chi cambia stato (una cella su tante). */
    useEvidenziatoUguale: (valore: T) => useSyncExternalStore(iscrivi, () => evidenziato === valore),
    evidenzia: (valore: T) => imposta(valore),
    /** A fine animazione: così lo stesso elemento si può evidenziare di nuovo. */
    fine: () => imposta(null),
  };
}

const movimento = creaEvidenza<number>();

/** Id del Movimento da evidenziare nel Registro, o `null`. */
export const useMovimentoEvidenziato = movimento.useEvidenziato;
export const evidenziaMovimento = movimento.evidenzia;
export const fineEvidenza = movimento.fine;

const valore = creaEvidenza<string>();

/** Chiave di una cella del Patrimonio: Voce, anno e mese del Valore. */
export function chiaveCella(voceId: number, anno: number, mese: number): string {
  return `${voceId}/${anno}/${mese}`;
}

/** La cella con chiave {@link chiaveCella} è da evidenziare? */
export const useCellaEvidenziata = valore.useEvidenziatoUguale;
export const evidenziaValore = valore.evidenzia;
export const fineEvidenzaValore = valore.fine;
