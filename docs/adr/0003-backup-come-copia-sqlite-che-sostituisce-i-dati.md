# Backup come copia SQLite che sostituisce i dati

Un Backup è una copia fedele del file SQLite dell'app, scritta con `VACUUM INTO` (consistente anche a connessione aperta, con gli stessi id di Movimenti e Categorie). Importarlo sostituisce tutti i dati del device, mai li unisce: il Backup viene validato, copiato e migrato in un file accanto a quello dei dati, poi rinominato al suo posto (operazione atomica) e la connessione viene riaperta. L'abbiamo preferito a un export JSON, che avrebbe richiesto un formato da versionare in parallelo allo schema e un import riga per riga da tenere allineato a vincoli e migrazioni, mentre la copia SQLite riusa le migrazioni esistenti. Abbiamo scartato anche l'unione (merge) dei dati: con id, Categorie omonime e archiviate in conflitto non esiste una regola che l'utente possa prevedere, e il caso d'uso (passare a un altro device o conservare una copia) chiede una sostituzione.

## Consequences

- Un Backup si riconosce da `PRAGMA application_id` (`0x5046_4E5A`, "PFNZ"), impostato dalla migrazione 2. I database della versione 1 (`application_id` 0) valgono come Backup solo con `user_version` ≥ 1 e le tabelle `categoria` e `movimento`; un `user_version` più recente di quello gestito dall'app viene rifiutato.
- Prima di ogni import si salva la copia pre-import accanto al file dei dati (`finanze.prima-import.sqlite`, solo l'ultima): l'annullamento dell'import la rimette al posto dei dati con la stessa sostituzione atomica. Esportare su questa copia o sul file dei dati viene rifiutato.
- Il Backup non contiene le preferenze locali (tema), che restano nel `localStorage`.
- L'import non è disponibile per `Finanze::in_memoria()`: i test del Backup usano file temporanei e fixture in `core/tests/fixtures/`.
- Se dopo la sostituzione il file dei dati non si riapre, `Finanze` non prosegue su un altro database: ogni operazione restituisce `DatiNonDisponibili` finché l'app non viene riavviata.
