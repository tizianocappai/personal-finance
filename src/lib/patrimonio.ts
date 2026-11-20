// Patrimonio: anno nella query string (`#/patrimonio?anno=2026`) e nomi dei lati.
import { useCallback } from "react";
import { useSearchParams } from "react-router";

import type { Lato } from "@/bindings/Lato";
import { annoDaRicerca } from "@/lib/riepilogo";

/** I due lati del Patrimonio nell'ordine in cui si mostrano, con il loro nome. */
export const LATI: readonly Lato[] = ["attivita", "passivita"];

export const NOMI_LATO: Record<Lato, string> = { attivita: "Attività", passivita: "Passività" };

/**
 * Anno scelto nel Patrimonio (default l'anno corrente) e funzione per
 * cambiarlo. Cambiare anno conserva gli altri parametri dell'URL.
 */
export function useAnnoPatrimonio() {
  const [ricerca, setRicerca] = useSearchParams();
  const anno = annoDaRicerca(ricerca);
  const imposta = useCallback(
    (nuovo: number) =>
      setRicerca(
        (attuale) => {
          const prossima = new URLSearchParams(attuale);
          prossima.set("anno", String(nuovo));
          return prossima;
        },
        { replace: true },
      ),
    [setRicerca],
  );
  return [anno, imposta] as const;
}
