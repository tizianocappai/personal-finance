// Filtro del Registro. Vive nella query string della route `/registro`
// (`#/registro?anno=2026&mese=3&tipo=uscita&categoria=5&conto=2`, oppure
// `conto=senza` per i Movimenti senza Conto), così chiunque può
// aprire il Registro già filtrato: dall'esterno usare `percorsoRegistro(...)`
// con `<Link to>` o `navigate()` (es. drill-down dal Riepilogo annuale).
import { useCallback, useMemo } from "react";
import { useSearchParams } from "react-router";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { FiltroConto } from "@/bindings/FiltroConto";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Movimento } from "@/bindings/Movimento";
import type { Tipo } from "@/bindings/Tipo";
import { CHIAVI_ORDINAMENTO } from "@/lib/ordinamento";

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

/** Default: anno corrente, tutti i mesi, entrambi i Tipi, tutte le Categorie e tutti i Conti. */
export function filtroPredefinito(): FiltroMovimenti {
  return { anno: annoCorrente(), mese: null, tipo: null, categoriaId: null, conto: null };
}

/** Valore di `conto` nella query string per i Movimenti senza Conto. */
const SENZA_CONTO = "senza";

/** `senza` → «Senza conto», un id → quel Conto, altro → nessun filtro. */
function contoDaTesto(testo: string | null): FiltroConto | null {
  if (testo === SENZA_CONTO) return { tipo: "senzaConto" };
  const id = intero(testo, 1, Number.MAX_SAFE_INTEGER);
  return id === null ? null : { tipo: "conto", id };
}

/** Inverso di `contoDaTesto`: anche il `value` del select Conto dei filtri. */
export function testoDaConto(conto: FiltroConto): string {
  return conto.tipo === "senzaConto" ? SENZA_CONTO : String(conto.id);
}

/** Valore del select Conto dei filtri (`""` = tutti i conti). */
export function valoreSelectConto(conto: FiltroConto | null): string {
  return conto ? testoDaConto(conto) : "";
}

/** Inverso di `valoreSelectConto`. */
export function contoDaSelect(valore: string): FiltroConto | null {
  return contoDaTesto(valore || null);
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
    conto: contoDaTesto(ricerca.get("conto")),
  };
}

/** Query string del filtro (senza `?`); i campi assenti non compaiono. */
export function ricercaDaFiltro(filtro: Partial<FiltroMovimenti>): string {
  const ricerca = new URLSearchParams();
  if (filtro.anno != null) ricerca.set("anno", String(filtro.anno));
  if (filtro.mese != null) ricerca.set("mese", String(filtro.mese));
  if (filtro.tipo != null) ricerca.set("tipo", filtro.tipo);
  if (filtro.categoriaId != null) ricerca.set("categoria", String(filtro.categoriaId));
  if (filtro.conto != null) ricerca.set("conto", testoDaConto(filtro.conto));
  return ricerca.toString();
}

/**
 * Percorso del Registro già filtrato, es. `percorsoRegistro({ anno: 2026, mese: 3 })`
 * o `percorsoRegistro({ anno: 2026, tipo: "uscita", conto: { tipo: "senzaConto" } })`.
 */
export function percorsoRegistro(filtro: Partial<FiltroMovimenti> = {}): string {
  const ricerca = ricercaDaFiltro(filtro);
  return ricerca ? `/registro?${ricerca}` : "/registro";
}

/** Un filtro oltre all'anno è impostato (mostra «Azzera filtri»). */
export function filtriAttivi(filtro: FiltroMovimenti): boolean {
  return filtro.mese !== null || filtro.tipo !== null || filtro.categoriaId !== null || filtro.conto !== null;
}

/** Nome del Conto filtrato: `Contanti`, `Senza conto`. `trova` cerca il Conto per id. */
export function etichettaConto(conto: FiltroConto, trova: (id: number) => Conto | undefined): string {
  if (conto.tipo === "senzaConto") return "Senza conto";
  return trova(conto.id)?.nome ?? "Conto sconosciuto";
}

/** `Marzo 2026 · Uscite · Spesa · Contanti` */
export function etichettaFiltro(filtro: FiltroMovimenti, categorie: Categoria[], conti: Conto[]): string {
  const periodo = filtro.mese ? `${MESI[filtro.mese - 1]} ${filtro.anno}` : String(filtro.anno);
  return [periodo, ...altriFiltri(filtro, categorie, conti)].join(" · ");
}

/** I filtri oltre al periodo: `Uscite`, `Spesa`, `Contanti`. */
export function altriFiltri(filtro: FiltroMovimenti, categorie: Categoria[], conti: Conto[]): string[] {
  const parti: string[] = [];
  if (filtro.tipo) parti.push(ETICHETTA_TIPO[filtro.tipo]);
  if (filtro.categoriaId !== null) {
    parti.push(categorie.find((c) => c.id === filtro.categoriaId)?.nome ?? "Categoria sconosciuta");
  }
  if (filtro.conto !== null) parti.push(etichettaConto(filtro.conto, (id) => conti.find((c) => c.id === id)));
  return parti;
}

/** Stessa regola di `FiltroMovimenti` in `core`, per sapere se un Movimento appena salvato è visibile. */
export function rispettaFiltro(movimento: Movimento, filtro: FiltroMovimenti): boolean {
  const [anno, mese] = movimento.data.split("-").map(Number);
  return (
    anno === filtro.anno &&
    (filtro.mese === null || mese === filtro.mese) &&
    (filtro.tipo === null || movimento.tipo === filtro.tipo) &&
    (filtro.categoriaId === null || movimento.categoriaId === filtro.categoriaId) &&
    (filtro.conto === null ||
      (filtro.conto.tipo === "senzaConto" ? movimento.contoId === null : movimento.contoId === filtro.conto.id))
  );
}

/**
 * Filtro corrente del Registro e funzione per cambiarlo (scrive nella query
 * string, senza nuove voci di cronologia, conservando l'ordinamento della
 * tabella). Cambiando Tipo, una Categoria di altro Tipo si azzera.
 */
export function useFiltroRegistro(categorie: Categoria[]) {
  const [ricerca, setRicerca] = useSearchParams();
  const filtro = useMemo(() => filtroDaRicerca(ricerca), [ricerca]);

  const imposta = useCallback(
    (modifica: Partial<FiltroMovimenti>) => {
      const nuovo = { ...filtro, ...modifica };
      const scelta = categorie.find((c) => c.id === nuovo.categoriaId);
      if (nuovo.tipo !== null && scelta && scelta.tipo !== nuovo.tipo) nuovo.categoriaId = null;
      const nuova = new URLSearchParams(ricercaDaFiltro(nuovo));
      for (const chiave of CHIAVI_ORDINAMENTO) {
        const valore = ricerca.get(chiave);
        if (valore !== null) nuova.set(chiave, valore);
      }
      setRicerca(nuova, { replace: true });
    },
    [filtro, ricerca, categorie, setRicerca],
  );

  const azzera = useCallback(
    () => imposta({ mese: null, tipo: null, categoriaId: null, conto: null }),
    [imposta],
  );

  return { filtro, imposta, azzera };
}
