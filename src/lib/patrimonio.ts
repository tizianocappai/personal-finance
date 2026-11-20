// Patrimonio: anno e vista nella query string (`#/patrimonio?anno=2026&vista=trimestre`) e nomi dei lati.
import { useCallback } from "react";
import { useSearchParams } from "react-router";

import type { Lato } from "@/bindings/Lato";
import type { Vista } from "@/bindings/Vista";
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
  const [ricerca, setRicerca] = useSearchParams();
  const vista = vistaDaRicerca(ricerca);
  const imposta = useCallback(
    (nuova: Vista) =>
      setRicerca(
        (attuale) => {
          const prossima = new URLSearchParams(attuale);
          if (nuova === "mese") prossima.delete("vista");
          else prossima.set("vista", nuova);
          return prossima;
        },
        { replace: true },
      ),
    [setRicerca],
  );
  return [vista, imposta] as const;
}
