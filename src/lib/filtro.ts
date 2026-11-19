// Filtro del Registro. Vive nella query string della route `/registro`
// (`#/registro?anno=2026&mese=3&tipo=uscita&categoria=5`), così chiunque può
// aprire il Registro già filtrato: dall'esterno usare `percorsoRegistro(...)`
// con `<Link to>` o `navigate()` (es. drill-down dal Riepilogo annuale).
import { useCallback, useMemo } from "react";
import { useSearchParams } from "react-router";

import type { Categoria } from "@/bindings/Categoria";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Movimento } from "@/bindings/Movimento";
import type { Tipo } from "@/bindings/Tipo";

export const MESI = [
  "Gennaio",
  "Febbraio",
  "Marzo",
  "Aprile",
  "Maggio",
  "Giugno",
  "Luglio",
  "Agosto",
  "Settembre",
  "Ottobre",
  "Novembre",
  "Dicembre",
] as const;

const ETICHETTA_TIPO: Record<Tipo, string> = { entrata: "Entrate", uscita: "Uscite" };

function annoCorrente(): number {
  return new Date().getFullYear();
}

/** Default: anno corrente, tutti i mesi, entrambi i Tipi, tutte le Categorie. */
export function filtroPredefinito(): FiltroMovimenti {
  return { anno: annoCorrente(), mese: null, tipo: null, categoriaId: null };
}

function intero(testo: string | null, min: number, max: number): number | null {
  if (testo === null || !/^\d+$/.test(testo)) return null;
  const n = Number(testo);
  return n >= min && n <= max ? n : null;
}

/** Legge il filtro dalla query string; valori assenti o non validi tornano al default. */
export function filtroDaRicerca(ricerca: URLSearchParams): FiltroMovimenti {
  const tipo = ricerca.get("tipo");
  return {
    anno: intero(ricerca.get("anno"), 1, 9999) ?? annoCorrente(),
    mese: intero(ricerca.get("mese"), 1, 12),
    tipo: tipo === "entrata" || tipo === "uscita" ? tipo : null,
    categoriaId: intero(ricerca.get("categoria"), 1, Number.MAX_SAFE_INTEGER),
  };
}

/** Query string del filtro (senza `?`); i campi assenti non compaiono. */
export function ricercaDaFiltro(filtro: Partial<FiltroMovimenti>): string {
  const ricerca = new URLSearchParams();
  if (filtro.anno != null) ricerca.set("anno", String(filtro.anno));
  if (filtro.mese != null) ricerca.set("mese", String(filtro.mese));
  if (filtro.tipo != null) ricerca.set("tipo", filtro.tipo);
  if (filtro.categoriaId != null) ricerca.set("categoria", String(filtro.categoriaId));
  return ricerca.toString();
}

/** Percorso del Registro già filtrato, es. `percorsoRegistro({ anno: 2026, mese: 3 })`. */
export function percorsoRegistro(filtro: Partial<FiltroMovimenti> = {}): string {
  const ricerca = ricercaDaFiltro(filtro);
  return ricerca ? `/registro?${ricerca}` : "/registro";
}

/** Un filtro oltre all'anno è impostato (mostra «Azzera filtri»). */
export function filtriAttivi(filtro: FiltroMovimenti): boolean {
  return filtro.mese !== null || filtro.tipo !== null || filtro.categoriaId !== null;
}

/** `Marzo 2026 · Uscite · Spesa` */
export function etichettaFiltro(filtro: FiltroMovimenti, categorie: Categoria[]): string {
  const parti = [filtro.mese ? `${MESI[filtro.mese - 1]} ${filtro.anno}` : String(filtro.anno)];
  if (filtro.tipo) parti.push(ETICHETTA_TIPO[filtro.tipo]);
  if (filtro.categoriaId !== null) {
    parti.push(categorie.find((c) => c.id === filtro.categoriaId)?.nome ?? "Categoria sconosciuta");
  }
  return parti.join(" · ");
}

/** Stessa regola di `FiltroMovimenti` in `core`, per sapere se un Movimento appena salvato è visibile. */
export function rispettaFiltro(movimento: Movimento, filtro: FiltroMovimenti): boolean {
  const [anno, mese] = movimento.data.split("-").map(Number);
  return (
    anno === filtro.anno &&
    (filtro.mese === null || mese === filtro.mese) &&
    (filtro.tipo === null || movimento.tipo === filtro.tipo) &&
    (filtro.categoriaId === null || movimento.categoriaId === filtro.categoriaId)
  );
}

/**
 * Filtro corrente del Registro e funzione per cambiarlo (scrive nella query
 * string, senza nuove voci di cronologia). Cambiando Tipo, una Categoria di
 * altro Tipo si azzera.
 */
export function useFiltroRegistro(categorie: Categoria[]) {
  const [ricerca, setRicerca] = useSearchParams();
  const filtro = useMemo(() => filtroDaRicerca(ricerca), [ricerca]);

  const imposta = useCallback(
    (modifica: Partial<FiltroMovimenti>) => {
      const nuovo = { ...filtro, ...modifica };
      const scelta = categorie.find((c) => c.id === nuovo.categoriaId);
      if (nuovo.tipo !== null && scelta && scelta.tipo !== nuovo.tipo) nuovo.categoriaId = null;
      setRicerca(ricercaDaFiltro(nuovo), { replace: true });
    },
    [filtro, categorie, setRicerca],
  );

  const azzera = useCallback(() => imposta({ mese: null, tipo: null, categoriaId: null }), [imposta]);

  return { filtro, imposta, azzera };
}
