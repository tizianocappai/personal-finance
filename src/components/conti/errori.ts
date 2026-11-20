import { ErroreComando } from "@/lib/api";

/** Errori sul nome di un Conto: vanno mostrati sotto il campo, non in un toast. */
const codiciDelNome = new Set(["nome_vuoto", "nome_conto_duplicato", "nome_conto_duplicato_archiviato"]);

/** Messaggio da mostrare vicino al campo nome, oppure `null` se l'errore è di altro tipo. */
export function erroreDelNomeConto(errore: unknown): string | null {
  return errore instanceof ErroreComando && codiciDelNome.has(errore.codice) ? errore.message : null;
}
