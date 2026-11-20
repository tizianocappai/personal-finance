// Ordinamento del Registro per colonna. È solo presentazione: `core` restituisce
// già tutti i Movimenti del filtro in ordine predefinito (`data DESC, id DESC`),
// qui si riordinano sul client. Vive nella query string accanto al filtro
// (`ordina=importo&verso=asc`), solo se diverso dal predefinito; il filtro non
// lo tocca e `percorsoRegistro` apre sempre l'ordine predefinito.
import { useCallback, useMemo } from "react";
import { useSearchParams } from "react-router";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { Movimento } from "@/bindings/Movimento";

export type ColonnaOrdinabile = "data" | "categoria" | "conto" | "descrizione" | "importo";
export type Verso = "asc" | "desc";
export interface Ordinamento {
  colonna: ColonnaOrdinabile;
  verso: Verso;
}

export const ORDINAMENTO_PREDEFINITO: Ordinamento = { colonna: "data", verso: "desc" };

/** Chiavi della query string, da conservare quando cambia il filtro. */
export const CHIAVI_ORDINAMENTO = ["ordina", "verso"] as const;

const COLONNE: readonly ColonnaOrdinabile[] = ["data", "categoria", "conto", "descrizione", "importo"];

/** Verso del primo clic: date e importi dal più grande, testi dalla A alla Z. */
const VERSO_NATURALE: Record<ColonnaOrdinabile, Verso> = {
  data: "desc",
  categoria: "asc",
  conto: "asc",
  descrizione: "asc",
  importo: "desc",
};

export function ePredefinito(ordinamento: Ordinamento): boolean {
  return (
    ordinamento.colonna === ORDINAMENTO_PREDEFINITO.colonna && ordinamento.verso === ORDINAMENTO_PREDEFINITO.verso
  );
}

/** Legge l'ordinamento dalla query string; valori assenti o non validi tornano al predefinito. */
export function ordinamentoDaRicerca(ricerca: URLSearchParams): Ordinamento {
  const colonna = COLONNE.find((c) => c === ricerca.get("ordina"));
  if (!colonna) return ORDINAMENTO_PREDEFINITO;
  const verso = ricerca.get("verso");
  return { colonna, verso: verso === "asc" || verso === "desc" ? verso : VERSO_NATURALE[colonna] };
}

/**
 * Ordinamento dopo un clic sull'intestazione di `colonna`. Data alterna
 * decrescente (il predefinito) e crescente; le altre colonne passano dal verso
 * naturale all'opposto e poi tornano al predefinito.
 */
export function prossimoOrdinamento(attuale: Ordinamento, colonna: ColonnaOrdinabile): Ordinamento {
  const naturale = VERSO_NATURALE[colonna];
  if (attuale.colonna !== colonna) return { colonna, verso: naturale };
  if (colonna === "data") return { colonna, verso: attuale.verso === "desc" ? "asc" : "desc" };
  return attuale.verso === naturale ? { colonna, verso: naturale === "asc" ? "desc" : "asc" } : ORDINAMENTO_PREDEFINITO;
}

// Italiano, senza distinguere maiuscole e accenti, numeri in ordine naturale («Conto 2» < «Conto 10»).
const collatore = new Intl.Collator("it", { sensitivity: "base", numeric: true });

/** Ordine predefinito: data più recente, poi id più alto. Usato anche a parità. */
function confrontaPredefinito(a: Movimento, b: Movimento): number {
  return b.data.localeCompare(a.data) || b.id - a.id;
}

/**
 * Copia dei Movimenti ordinata. I valori vuoti (nessun Conto, nessuna
 * Descrizione) vanno sempre in fondo; a parità vale l'ordine predefinito.
 * L'Importo si confronta con il segno: Entrate positive, Uscite negative.
 */
export function ordinaMovimenti(
  movimenti: readonly Movimento[],
  ordinamento: Ordinamento,
  categorie: readonly Categoria[],
  conti: readonly Conto[],
): Movimento[] {
  const { colonna, verso } = ordinamento;
  const segno = verso === "asc" ? 1 : -1;
  const nomeCategoria = new Map(categorie.map((c) => [c.id, c.nome]));
  const nomeConto = new Map(conti.map((c) => [c.id, c.nome]));

  const testo = (m: Movimento): string | null => {
    if (colonna === "categoria") return nomeCategoria.get(m.categoriaId) ?? null;
    if (colonna === "conto") return m.contoId === null ? null : (nomeConto.get(m.contoId) ?? null);
    if (colonna === "descrizione") return m.descrizione || null;
    return null;
  };
  const importoConSegno = (m: Movimento) => (m.tipo === "entrata" ? m.importo : -m.importo);

  return [...movimenti].sort((a, b) => {
    if (colonna === "data") return segno * a.data.localeCompare(b.data) || confrontaPredefinito(a, b);
    if (colonna === "importo") return segno * (importoConSegno(a) - importoConSegno(b)) || confrontaPredefinito(a, b);
    const ta = testo(a);
    const tb = testo(b);
    if (ta === null || tb === null) return (ta === null ? 1 : 0) - (tb === null ? 1 : 0) || confrontaPredefinito(a, b);
    return segno * collatore.compare(ta, tb) || confrontaPredefinito(a, b);
  });
}

const NOME_COLONNA: Record<ColonnaOrdinabile, string> = {
  data: "Data",
  categoria: "Categoria",
  conto: "Conto",
  descrizione: "Descrizione",
  importo: "Importo",
};

/** Per la `caption`: «dal più recente», «ordinati per Importo, dal più alto». */
export function descriviOrdinamento({ colonna, verso }: Ordinamento): string {
  if (colonna === "data") return verso === "desc" ? "dal più recente" : "dal meno recente";
  if (colonna === "importo") return `ordinati per Importo, ${verso === "desc" ? "dal più alto" : "dal più basso"}`;
  return `ordinati per ${NOME_COLONNA[colonna]}, ${verso === "asc" ? "dalla A alla Z" : "dalla Z alla A"}`;
}

/**
 * Ordinamento corrente del Registro e funzione per cambiarlo con un clic
 * sull'intestazione. Scrive nella query string senza nuove voci di cronologia
 * e lascia intatto il filtro.
 */
export function useOrdinamentoRegistro() {
  const [ricerca, setRicerca] = useSearchParams();
  const ordinamento = useMemo(() => ordinamentoDaRicerca(ricerca), [ricerca]);

  const ordinaPer = useCallback(
    (colonna: ColonnaOrdinabile) => {
      const prossimo = prossimoOrdinamento(ordinamento, colonna);
      const nuova = new URLSearchParams(ricerca);
      for (const chiave of CHIAVI_ORDINAMENTO) nuova.delete(chiave);
      if (!ePredefinito(prossimo)) {
        nuova.set("ordina", prossimo.colonna);
        nuova.set("verso", prossimo.verso);
      }
      setRicerca(nuova, { replace: true });
    },
    [ordinamento, ricerca, setRicerca],
  );

  return { ordinamento, ordinaPer };
}
