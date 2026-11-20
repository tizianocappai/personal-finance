import { ErroreComando } from "@/lib/api";

/** Errori sul nome di una Categoria: vanno mostrati sotto il campo, non in un toast. */
const codiciDelNome = new Set(["nome_vuoto", "nome_categoria_duplicato", "nome_categoria_duplicato_archiviata"]);

/** Messaggio da mostrare vicino al campo nome, oppure `null` se l'errore è di altro tipo. */
export function erroreDelNome(errore: unknown): string | null {
  return errore instanceof ErroreComando && codiciDelNome.has(errore.codice) ? errore.message : null;
}
