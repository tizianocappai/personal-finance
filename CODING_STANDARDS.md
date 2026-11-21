# Coding standards

Regole di giudizio che il revisore applica al diff. Le regole meccaniche stanno in `pnpm check` (ESLint, clippy, rustfmt, test): qui c'è solo quello che nessun check può verificare.

## Dominio

- **Le regole stanno in `core`.** Il frontend chiama comandi sottili e mostra i risultati. Un'operazione di dominio fatta da più comandi in sequenza nel frontend (es. crea + archivia per annullare un'eliminazione) va in un'unica operazione di `Finanze`, in una transazione, con un test sulla facciata. Eccezione ammessa (ADR 0002): ripetere una validazione nel frontend per il feedback immediato, con gli stessi testi di `core`.
- **Un termine per concetto, quello di `GLOSSARY.md`.** Un verbo nuovo per un'azione di dominio va prima nel glossario. Due nomi per la stessa cosa, o lo stesso nome per due cose, è un difetto.
- **Il denaro resta in centesimi interi fino alla formattazione**, anche nei dati passati ai grafici. La conversione in euro avviene solo in `src/lib/formato.ts`.
- **Aggregazioni in SQL** (`GROUP BY` su centesimi), non sommate in Rust o nel frontend.

## Test

- Un test descrive un comportamento con le parole del glossario e passa solo dalla facciata pubblica di `pf_core` su `Finanze::in_memoria()`. Niente SQL nei test, niente funzioni private.
- Eccezione: l'area Backup (`core/tests/backup.rs`) lavora su file, quindi usa `Finanze::apri` su una cartella temporanea (`tempfile`) e Backup di prova in `core/tests/fixtures/`. Le fixture sono file `.sqlite` committati, mai generati con SQL nei test.

## Frontend

- Logica ripetuta tra form o righe simili (stati della bozza, ordine dei campi, gestione errori) va in un modulo condiviso, come `formMovimento.tsx`.
- Ogni stringa visibile è in italiano.
- Entrate e Uscite si distinguono sempre anche senza colore (segno, etichetta, tratteggio).

## Riferimenti

Struttura e punti di estensione: `docs/architettura.md` e i file per area in `docs/architettura/`. Stack: `docs/adr/0002-stack-tauri-react-rusqlite.md`.
