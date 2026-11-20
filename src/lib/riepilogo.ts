// Riepilogo annuale: anno nella query string (`#/riepilogo?anno=2026`) e
// drill-down verso il Registro filtrato, con la barra «Dal Riepilogo annuale».
import { useCallback } from "react";
import { useLocation, useNavigate, useSearchParams } from "react-router";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Tipo } from "@/bindings/Tipo";
import { MESI, etichettaConto, percorsoRegistro } from "@/lib/filtro";

export const ETICHETTA_TIPO: Record<Tipo, string> = { entrata: "Entrate", uscita: "Uscite" };

/** Percorso del Riepilogo di un anno. */
export function percorsoRiepilogo(anno: number): string {
  return `/riepilogo?anno=${anno}`;
}

/** Anno del parametro `anno` (default l'anno corrente); lo usa anche il Patrimonio. */
export function annoDaRicerca(ricerca: URLSearchParams): number {
  const testo = ricerca.get("anno");
  const anno = testo && /^\d{1,4}$/.test(testo) ? Number(testo) : NaN;
  return anno >= 1 ? anno : new Date().getFullYear();
}

/** Anno scelto nel Riepilogo (default l'anno corrente) e funzione per cambiarlo. */
export function useAnnoRiepilogo() {
  const [ricerca, setRicerca] = useSearchParams();
  const anno = annoDaRicerca(ricerca);
  const imposta = useCallback(
    (nuovo: number) => setRicerca(`anno=${nuovo}`, { replace: true }),
    [setRicerca],
  );
  return [anno, imposta] as const;
}

/** Anno del Riepilogo nell'URL corrente, se si è sul Riepilogo (per il tab «Registro»). */
export function annoDelRiepilogo(pathname: string, search: string): number | null {
  return pathname === "/riepilogo" ? annoDaRicerca(new URLSearchParams(search)) : null;
}

/** Stato di navigazione che il Registro riceve da un drill-down. */
export type ProvenienzaRiepilogo = { anno: number; etichetta: string };

/**
 * Celle cliccabili del Riepilogo: ognuna corrisponde a un filtro del Registro
 * (anno sempre; mese, Tipo e Categoria secondo la cella).
 */
export type Destinazione = Pick<FiltroMovimenti, "anno"> & Partial<Omit<FiltroMovimenti, "anno">>;

/** Nomi di Categorie e Conti per le etichette delle destinazioni, per id. */
export type NomiRiepilogo = { categorie: Map<number, Categoria>; conti: Map<number, Conto> };

/** `Spesa · Marzo 2026`, `Uscite · Marzo 2026`, `Contanti · Uscite · 2026`, `Senza conto · Entrate · 2026` */
export function etichettaDestinazione(d: Destinazione, nomi: NomiRiepilogo): string {
  const cosa =
    d.categoriaId != null
      ? (nomi.categorie.get(d.categoriaId)?.nome ?? "Categoria sconosciuta")
      : d.tipo
        ? ETICHETTA_TIPO[d.tipo]
        : "Tutti i movimenti";
  const quando = d.mese ? `${MESI[d.mese - 1]} ${d.anno}` : String(d.anno);
  const parti = [cosa, quando];
  if (d.conto) parti.unshift(etichettaConto(d.conto, (id) => nomi.conti.get(id)));
  return parti.join(" · ");
}

/** Apre il Registro filtrato sulla destinazione, con la barra di ritorno. */
export function useApriNelRegistro() {
  const navigate = useNavigate();
  return useCallback(
    (d: Destinazione, etichetta: string) => {
      const stato: { daRiepilogo: ProvenienzaRiepilogo } = { daRiepilogo: { anno: d.anno, etichetta } };
      navigate(percorsoRegistro(d), { state: stato });
    },
    [navigate],
  );
}

/**
 * Provenienza del drill-down, se il Registro è stato aperto dal Riepilogo.
 * Cambiare un filtro riscrive la query string senza stato: la barra sparisce.
 */
export function useProvenienzaRiepilogo(): ProvenienzaRiepilogo | null {
  const { state } = useLocation();
  const provenienza = (state as { daRiepilogo?: ProvenienzaRiepilogo } | null)?.daRiepilogo;
  return provenienza && typeof provenienza.anno === "number" ? provenienza : null;
}

/** Posizione di un mese rispetto a oggi: determina «in corso», «futuro», «Nessun movimento». */
export type StatoMese = "passato" | "corrente" | "futuro";

export function statoMese(anno: number, mese: number, oggi = new Date()): StatoMese {
  const a = oggi.getFullYear();
  const m = oggi.getMonth() + 1;
  if (anno > a || (anno === a && mese > m)) return "futuro";
  return anno === a && mese === m ? "corrente" : "passato";
}
