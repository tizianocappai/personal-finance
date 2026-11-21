# core

Regole generali del crate `pf-core`: facciata, migrazioni, errori, convenzioni SQL e serde. Le regole di un'area stanno nel suo file.

- Facciata unica `Finanze` in `core/src/lib.rs`: possiede la connessione, si apre con `Finanze::apri(path)` o `Finanze::in_memoria()`. Ogni operazione è un `pub fn` che delega a una funzione del modulo di area (`categoria.rs`, `conto.rs`, `movimento.rs`, `riepilogo.rs`, `categoria_patrimoniale.rs`, `voce_patrimoniale.rs`, `valore.rs`, `patrimonio.rs`).
- Scritture dentro `self.conn.transaction()`.
- Migrazioni: `MIGRAZIONI` in `core/src/schema.rs`, indice + 1 = `PRAGMA user_version`. Una migrazione già rilasciata non si modifica: se ne aggiunge una in coda. Il seed delle Categorie predefinite sta nella migrazione 1.
- Il DB garantisce la coerenza Tipo-Categoria con la FK composta `movimento(categoria_id, tipo) → categoria(id, tipo)`.
- `nome_chiave` (trim + minuscole) si calcola in Rust: `lower()` di SQLite tratta solo l'ASCII.
- Ordine stabile dei Movimenti: `data DESC, id DESC`. È anche l'ordine predefinito del Registro; l'ordinamento per colonna si fa sul client (`src/lib/ordinamento.ts`).
- Errori: `Errore` (messaggio in italiano) e `CodiceErrore` (codice stabile) in `core/src/errore.rs`. Una nuova variante va in entrambi e in `Errore::codice()`. Verso il frontend arriva come `ErroreApp { codice, messaggio }`.
- Struct con nomi composti che attraversano Tauri: `#[serde(rename_all = "camelCase")]`.
