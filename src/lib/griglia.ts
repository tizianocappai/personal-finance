import { createContext, useContext, useMemo, useState } from "react";

import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";

/**
 * Navigazione a griglia della tabella del Patrimonio, come un foglio di
 * calcolo: una sola cella di Valore attiva (roving tabindex), le frecce la
 * spostano senza aprirla.
 */

/** Cella di Valore nella griglia: la Voce (riga) e il mese di riferimento del periodo (colonna). */
export type Posizione = { voceId: number; mese: number };

/**
 * Dove va la cella attiva: dopo un tasto di navigazione o dopo aver salvato
 * (Invio scende, Tab va a destra, Maiusc+Tab a sinistra).
 */
export type Direzione = "su" | "giu" | "sinistra" | "destra" | "inizioRiga" | "fineRiga" | "inizio" | "fine";

/** Tasti di navigazione della cella non aperta (pattern «grid» di WAI-ARIA). */
export function direzioneDaTasto(evento: { key: string; ctrlKey: boolean; metaKey: boolean }): Direzione | null {
  const tuttaLaGriglia = evento.ctrlKey || evento.metaKey;
  switch (evento.key) {
    case "ArrowUp":
      return "su";
    case "ArrowDown":
      return "giu";
    case "ArrowLeft":
      return "sinistra";
    case "ArrowRight":
      return "destra";
    case "Home":
      return tuttaLaGriglia ? "inizio" : "inizioRiga";
    case "End":
      return tuttaLaGriglia ? "fine" : "fineRiga";
    default:
      return null;
  }
}

/**
 * Cella raggiunta da `da` in `direzione`, dati gli id delle Voci in ordine di
 * riga e i mesi delle colonne. Ai bordi resta ferma: niente giro a capo.
 */
export function sposta(da: Posizione, direzione: Direzione, voci: number[], mesi: number[]): Posizione {
  const riga = Math.max(0, voci.indexOf(da.voceId));
  const colonna = Math.max(0, mesi.indexOf(da.mese));
  const destinazioni: Record<Direzione, [number, number]> = {
    su: [riga - 1, colonna],
    giu: [riga + 1, colonna],
    sinistra: [riga, colonna - 1],
    destra: [riga, colonna + 1],
    inizioRiga: [riga, 0],
    fineRiga: [riga, mesi.length - 1],
    inizio: [0, 0],
    fine: [voci.length - 1, mesi.length - 1],
  };
  const [r, c] = destinazioni[direzione];
  const limita = (i: number, n: number) => Math.min(Math.max(i, 0), n - 1);
  return { voceId: voci[limita(r, voci.length)] ?? da.voceId, mese: mesi[limita(c, mesi.length)] ?? da.mese };
}

/** Attributo che identifica il bottone di una cella, per spostarci il focus. */
export function attributoCella({ voceId, mese }: Posizione): string {
  return `${voceId}/${mese}`;
}

export type Griglia = {
  /** La cella con `tabIndex` 0: l'unica raggiungibile con Tab. */
  attiva: Posizione | null;
  /** La cella ha ricevuto il focus (clic, Tab, frecce): diventa l'attiva. */
  onAttiva: (posizione: Posizione) => void;
  /** Sposta cella attiva e focus da `da` in `direzione`. */
  onSposta: (da: Posizione, direzione: Direzione) => void;
};

export const ContestoGriglia = createContext<Griglia>({
  attiva: null,
  onAttiva: () => {},
  onSposta: () => {},
});

export function useGriglia(): Griglia {
  return useContext(ContestoGriglia);
}

/**
 * Stato della griglia di un Patrimonio annuale: la cella attiva (roving
 * tabindex) e lo spostamento del focus. Finché l'utente non ne sceglie una, o
 * se la sua sparisce (anno cambiato, Voce non più mostrata), è attiva la prima.
 */
export function useStatoGriglia(patrimonio: PatrimonioAnnuale): Griglia {
  const [scelta, setScelta] = useState<Posizione | null>(null);
  const { voci, mesi, prima } = useMemo(() => {
    const voci = patrimonio.lati.flatMap((l) => l.categorie.flatMap((c) => c.voci.map((v) => v.id)));
    const mesi = patrimonio.periodi.map((p) => p.mese);
    const prima = voci[0] !== undefined && mesi[0] !== undefined ? { voceId: voci[0], mese: mesi[0] } : null;
    return { voci, mesi, prima };
  }, [patrimonio]);
  const valida = scelta !== null && voci.includes(scelta.voceId) && mesi.includes(scelta.mese);
  const attiva = valida ? scelta : prima;
  return useMemo(
    () => ({
      attiva,
      onAttiva: setScelta,
      onSposta: (da, direzione) => {
        const a = sposta(da, direzione, voci, mesi);
        setScelta(a);
        // Le altre celle sono già montate: il focus si sposta subito.
        document.querySelector<HTMLElement>(`[data-cella="${attributoCella(a)}"]`)?.focus();
      },
    }),
    [attiva, voci, mesi],
  );
}
