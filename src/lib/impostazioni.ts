// Pagina Impostazioni: la sezione aperta sta nella query string
// (`#/impostazioni?sezione=conti`), solo se diversa da «Categorie».
import { useCallback } from "react";
import { useSearchParams } from "react-router";

/** Le sezioni della pagina nell'ordine dei tab (nomi in `NOMI_SEZIONE`). */
export const SEZIONI_IMPOSTAZIONI = ["categorie", "conti", "categorie-patrimoniali"] as const;

export type SezioneImpostazioni = (typeof SEZIONI_IMPOSTAZIONI)[number];

export const NOMI_SEZIONE: Record<SezioneImpostazioni, string> = {
  categorie: "Categorie",
  conti: "Conti",
  "categorie-patrimoniali": "Categorie patrimoniali",
};

const PREDEFINITA: SezioneImpostazioni = "categorie";

const PERCORSO = "/impostazioni";

function sezioneDaRicerca(ricerca: URLSearchParams): SezioneImpostazioni {
  const valore = ricerca.get("sezione");
  return SEZIONI_IMPOSTAZIONI.find((s) => s === valore) ?? PREDEFINITA;
}

/** Percorso della pagina Impostazioni, già sulla `sezione` (default «Categorie»). */
export function percorsoImpostazioni(sezione: SezioneImpostazioni = PREDEFINITA): string {
  return sezione === PREDEFINITA ? PERCORSO : `${PERCORSO}?sezione=${sezione}`;
}

/**
 * Sezione aperta (default «Categorie») e funzione per cambiarla sul posto
 * (`replace`: cambiare tab non aggiunge voci alla cronologia).
 */
export function useSezioneImpostazioni() {
  const [ricerca, setRicerca] = useSearchParams();
  const imposta = useCallback(
    (nuova: SezioneImpostazioni) =>
      setRicerca(
        (attuale) => {
          const prossima = new URLSearchParams(attuale);
          if (nuova === PREDEFINITA) prossima.delete("sezione");
          else prossima.set("sezione", nuova);
          return prossima;
        },
        { replace: true },
      ),
    [setRicerca],
  );
  return [sezioneDaRicerca(ricerca), imposta] as const;
}

/**
 * Apre la pagina Impostazioni da fuori dal router (menu nativo ⌘,). Se è già
 * aperta non fa nulla, così resta sulla sezione scelta.
 */
export function apriImpostazioni(): void {
  if (window.location.hash.startsWith(`#${PERCORSO}`)) return;
  window.location.hash = `#${PERCORSO}`;
}
