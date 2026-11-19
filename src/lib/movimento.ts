// Validazione del form Movimento, solo per feedback immediato: la verità è in
// `core` (`Importo::da_testo`, `Finanze::crea_movimento`), che ripete ogni
// controllo. I testi coincidono con i messaggi di `core`.
import type { Categoria } from "@/bindings/Categoria";
import type { CodiceErrore } from "@/bindings/CodiceErrore";
import type { Tipo } from "@/bindings/Tipo";

export type CampoMovimento = "data" | "categoria" | "importo" | "descrizione";
export type ErroriMovimento = Partial<Record<CampoMovimento, string>>;

export const MAX_DESCRIZIONE = 200;
const MAX_CENTESIMI = 99_999_999_999;
const NON_VALIDO = "Importo non valido: usa il formato 1.234,56";

/** Stesse regole di `Importo::da_testo` in `core`. */
export function interpretaImporto(testo: string): { centesimi: number } | { errore: string } {
  let s = testo.replace(/[\s€]/g, "");
  if (!s) return { errore: "Inserisci un importo." };
  if (s.startsWith("-")) return { errore: "L'importo è sempre positivo: il segno lo decide il Tipo." };
  if (s.includes(",")) {
    if (!/^(\d{1,3}(\.\d{3})+|\d+),\d*$/.test(s)) return { errore: NON_VALIDO };
    s = s.replace(/\./g, "").replace(",", ".");
  } else if (/^\d{1,3}(\.\d{3})+$/.test(s)) {
    s = s.replace(/\./g, "");
  } else if (!/^\d+(\.\d*)?$/.test(s)) {
    return { errore: NON_VALIDO };
  }
  const [interi = "", decimali = ""] = s.split(".");
  if (decimali.length > 2) return { errore: "Al massimo due decimali." };
  const cifre = interi.replace(/^0+/, "");
  if (cifre.length > 12) return { errore: "Massimo 999.999.999,99 €." };
  const centesimi = Number(cifre || "0") * 100 + Number(decimali.padEnd(2, "0"));
  if (centesimi === 0) return { errore: "L'importo deve essere maggiore di zero." };
  if (centesimi > MAX_CENTESIMI) return { errore: "Massimo 999.999.999,99 €." };
  return { centesimi };
}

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
  importo: string;
  descrizione: string;
}

/**
 * Stesse regole di `core`. `archiviataAmmessa`: in modifica, la Categoria già
 * assegnata al Movimento, ammessa anche se archiviata.
 */
export function validaMovimento(
  bozza: BozzaMovimento,
  categorie: Categoria[],
  archiviataAmmessa: number | null = null,
): ErroriMovimento {
  const errori: ErroriMovimento = {};
  if (!dataValida(bozza.data)) errori.data = "Inserisci una data valida.";

  const categoria = categorie.find((c) => c.id === bozza.categoriaId);
  if (!categoria) errori.categoria = "Scegli una categoria.";
  else if (categoria.tipo !== bozza.tipo)
    errori.categoria = `«${categoria.nome}» è una categoria di ${categoria.tipo === "entrata" ? "Entrata" : "Uscita"}.`;
  else if (categoria.archiviata && categoria.id !== archiviataAmmessa) errori.categoria = "Categoria archiviata: scegline una attiva.";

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
