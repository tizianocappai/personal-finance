// Patrimonio: anno e vista nella query string (`#/patrimonio?anno=2026&vista=trimestre`), nomi dei lati e dei periodi.
import { useCallback } from "react";
import { useSearchParams } from "react-router";

import type { Lato } from "@/bindings/Lato";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import type { Vista } from "@/bindings/Vista";
import { MESI } from "@/lib/filtro";
import { annoDaRicerca } from "@/lib/riepilogo";

/** I due lati del Patrimonio nell'ordine in cui si mostrano, con il loro nome. */
export const LATI: readonly Lato[] = ["attivita", "passivita"];

export const NOMI_LATO: Record<Lato, string> = { attivita: "Attività", passivita: "Passività" };

/** Nome completo del periodo, per intestazioni e screen reader: il mese, oppure «1° trimestre». */
export function nomePeriodo(periodo: PeriodoPatrimonio): string {
  if (periodo.trimestre !== null) return `${periodo.trimestre}° trimestre`;
  return nomeMese(periodo.mese);
}

/** Nome del mese (1–12), con l'iniziale maiuscola. */
export function nomeMese(mese: number): string {
  return MESI[mese - 1] ?? String(mese);
}

/**
 * La query string del Patrimonio e la funzione che la modifica sul posto
 * (`replace`, senza voce nella cronologia), conservando gli altri parametri.
 */
function useRicercaPatrimonio() {
  const [ricerca, setRicerca] = useSearchParams();
  const modifica = useCallback(
    (cambia: (prossima: URLSearchParams) => void) =>
      setRicerca(
        (attuale) => {
          const prossima = new URLSearchParams(attuale);
          cambia(prossima);
          return prossima;
        },
        { replace: true },
      ),
    [setRicerca],
  );
  return [ricerca, modifica] as const;
}

/**
 * Anno scelto nel Patrimonio (default l'anno corrente) e funzione per
 * cambiarlo. Cambiare anno conserva gli altri parametri dell'URL.
 */
export function useAnnoPatrimonio() {
  const [ricerca, modifica] = useRicercaPatrimonio();
  const imposta = useCallback((nuovo: number) => modifica((p) => p.set("anno", String(nuovo))), [modifica]);
  return [annoDaRicerca(ricerca), imposta] as const;
}

/** Le viste del Patrimonio nell'ordine dell'interruttore, con il loro nome. */
export const VISTE: readonly Vista[] = ["mese", "trimestre"];

export const NOMI_VISTA: Record<Vista, string> = { mese: "Mese", trimestre: "Trimestre" };

/** `vista` dell'URL: Trimestre solo se scritto esplicitamente, altrimenti Mese. */
function vistaDaRicerca(ricerca: URLSearchParams): Vista {
  return ricerca.get("vista") === "trimestre" ? "trimestre" : "mese";
}

/**
 * Vista scelta nel Patrimonio (default Mese) e funzione per cambiarla.
 * `vista` resta nell'URL solo se diversa da Mese; cambiarla conserva gli altri
 * parametri. Cambiare vista non tocca alcun Valore (ADR 0004).
 */
export function useVistaPatrimonio() {
  const [ricerca, modifica] = useRicercaPatrimonio();
  const imposta = useCallback(
    (nuova: Vista) =>
      modifica((p) => {
        if (nuova === "mese") p.delete("vista");
        else p.set("vista", nuova);
      }),
    [modifica],
  );
  return [vistaDaRicerca(ricerca), imposta] as const;
}
