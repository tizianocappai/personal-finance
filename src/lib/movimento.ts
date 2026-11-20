// Validazione del form Movimento, solo per feedback immediato: la verità è in
// `core` (`Importo::da_testo`, `Finanze::crea_movimento`), che ripete ogni
// controllo. I testi coincidono con i messaggi di `core`.
import type { Categoria } from "@/bindings/Categoria";
import type { CodiceErrore } from "@/bindings/CodiceErrore";
import type { Conto } from "@/bindings/Conto";
import type { Tipo } from "@/bindings/Tipo";
import { interpretaImporto } from "@/lib/formato";

export type CampoMovimento = "data" | "categoria" | "conto" | "importo" | "descrizione";
export type ErroriMovimento = Partial<Record<CampoMovimento, string>>;

export const MAX_DESCRIZIONE = 200;

function dataValida(data: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(data)) return false;
  const [a = 0, m = 0, g = 0] = data.split("-").map(Number);
  const d = new Date(a, m - 1, g);
  d.setFullYear(a); // `new Date` sposta gli anni 0-99 nel 1900
  return d.getFullYear() === a && d.getMonth() === m - 1 && d.getDate() === g;
}

export interface BozzaMovimento {
  data: string;
  tipo: Tipo;
  categoriaId: number | null;
  /** `null`: «Nessun conto». */
  contoId: number | null;
  importo: string;
  descrizione: string;
}

/** In modifica: Categoria e Conto già assegnati al Movimento, ammessi anche se archiviati. */
export interface GiaAssegnati {
  categoriaId: number;
  contoId: number | null;
}

/** Stesse regole di `core`; `giaAssegnati` solo in modifica. */
export function validaMovimento(
  bozza: BozzaMovimento,
  categorie: Categoria[],
  conti: Conto[],
  giaAssegnati: GiaAssegnati | null = null,
): ErroriMovimento {
  const errori: ErroriMovimento = {};
  if (!dataValida(bozza.data)) errori.data = "Inserisci una data valida.";

  const categoria = categorie.find((c) => c.id === bozza.categoriaId);
  if (!categoria) errori.categoria = "Scegli una categoria.";
  else if (categoria.tipo !== bozza.tipo)
    errori.categoria = `«${categoria.nome}» è una categoria di ${categoria.tipo === "entrata" ? "Entrata" : "Uscita"}.`;
  else if (categoria.archiviata && categoria.id !== giaAssegnati?.categoriaId)
    errori.categoria = "Categoria archiviata: scegline una attiva.";

  if (bozza.contoId !== null) {
    const conto = conti.find((c) => c.id === bozza.contoId);
    if (!conto) errori.conto = "Conto non trovato.";
    else if (conto.archiviato && conto.id !== giaAssegnati?.contoId) errori.conto = "Conto archiviato: scegline uno attivo.";
  }

  const importo = interpretaImporto(bozza.importo);
  if ("errore" in importo) errori.importo = importo.errore;

  const descrizione = bozza.descrizione.trim();
  if (/[\r\n]/.test(descrizione)) errori.descrizione = "La descrizione sta su una sola riga.";
  else if ([...descrizione].length > MAX_DESCRIZIONE)
    errori.descrizione = `Massimo ${MAX_DESCRIZIONE} caratteri (ora ${[...descrizione].length}).`;

  return errori;
}

/** Campo del form a cui si riferisce un errore di `core`, se c'è. */
export function campoDiErrore(codice: CodiceErrore | "sconosciuto"): CampoMovimento | null {
  switch (codice) {
    case "data_non_valida":
      return "data";
    case "categoria_non_trovata":
    case "categoria_archiviata":
    case "categoria_di_altro_tipo":
      return "categoria";
    case "conto_non_trovato":
    case "conto_archiviato":
      return "conto";
    case "importo_mancante":
    case "importo_non_valido":
    case "importo_negativo":
    case "importo_zero":
    case "importo_troppi_decimali":
    case "importo_troppo_grande":
      return "importo";
    case "descrizione_su_piu_righe":
    case "descrizione_troppo_lunga":
      return "descrizione";
    default:
      return null;
  }
}
