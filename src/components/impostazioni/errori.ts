import type { CodiceErrore } from "@/bindings/CodiceErrore";
import { ErroreComando } from "@/lib/api";

/** Errori sul nome di una Categoria: vanno mostrati sotto il campo, non in un toast. */
export const CODICI_NOME_CATEGORIA: ReadonlySet<CodiceErrore> = new Set([
  "nome_vuoto",
  "nome_categoria_duplicato",
  "nome_categoria_duplicato_archiviata",
]);

/** Errori sul nome di un Conto: vanno mostrati sotto il campo, non in un toast. */
export const CODICI_NOME_CONTO: ReadonlySet<CodiceErrore> = new Set([
  "nome_vuoto",
  "nome_conto_duplicato",
  "nome_conto_duplicato_archiviato",
]);

/** Errori sul nome di una Categoria patrimoniale: vanno mostrati sotto il campo, non in un toast. */
export const CODICI_NOME_CATEGORIA_PATRIMONIALE: ReadonlySet<CodiceErrore> = new Set([
  "nome_vuoto",
  "nome_categoria_patrimoniale_duplicato",
  "nome_categoria_patrimoniale_duplicato_archiviata",
]);

/** Errori sul nome di una Voce patrimoniale: vanno mostrati sotto il campo, non in un toast. */
export const CODICI_NOME_VOCE_PATRIMONIALE: ReadonlySet<CodiceErrore> = new Set([
  "nome_vuoto",
  "nome_voce_patrimoniale_duplicato",
  "nome_voce_patrimoniale_duplicato_chiusa",
]);

/**
 * Messaggio da mostrare vicino al campo nome se il codice dell'errore è tra
 * `codici`, oppure `null` se l'errore è di altro tipo.
 */
export function erroreDelNome(errore: unknown, codici: ReadonlySet<CodiceErrore>): string | null {
  return errore instanceof ErroreComando && errore.codice !== "sconosciuto" && codici.has(errore.codice)
    ? errore.message
    : null;
}
