# Architettura

Come è fatto il codice e dove si tocca per aggiungere qualcosa. Il perché delle scelte di stack sta in `docs/adr/0002-stack-tauri-react-rusqlite.md`.

## Moduli

- `core/`: crate `pf-core` (lib `pf_core`), tutto il dominio, nessuna dipendenza da Tauri. Non si chiama `core` perché collide con il crate built-in di Rust.
- `src-tauri/`: app Tauri. Ogni comando delega a `Finanze` in una riga.
- `src/`: frontend React. `src/bindings/` è generato da ts-rs: si rigenera con `cargo test` (o `pnpm bindings`) e si committa.

## Per area

Leggi il file dell'area che tocchi, non tutti:

- `docs/architettura/core.md`: facciata `Finanze`, migrazioni, errori, convenzioni SQL e serde. Ogni modifica a `core`.
- `docs/architettura/patrimonio.md`: Categorie patrimoniali, Voci, Valori, `patrimonio_annuale`, Andamento, pagina e tabella Patrimonio.
- `docs/architettura/registro.md`: Movimenti, filtri, form e modifica nel Registro, Riepilogo annuale e Statistiche mensili.
- `docs/architettura/frontend.md`: tab e Impostazioni, menu nativo, chiavi TanStack Query, formati, colori, tema, aggiunta di un componente shadcn/ui.
- `docs/architettura/backup.md`: export e import del Backup; ogni tabella nuova.

## Aggiungere un'operazione

1. Test in `core/tests/<area>.rs` su `Finanze::in_memoria()`, solo API pubblica. Eccezione: il Backup si testa su file temporanei (`Finanze::apri` in una cartella `tempfile`) e fixture in `core/tests/fixtures/`.
2. `pub fn` su `Finanze`; i tipi pubblici nuovi con `#[derive(Serialize, Deserialize, TS)] #[ts(export)]`, riesportati da `lib.rs`.
3. Comando in `src-tauri/src/lib.rs` e voce in `generate_handler![...]`. Gli argomenti arrivano in camelCase.
4. `cargo test`, poi commit dei nuovi `src/bindings/*.ts`.
5. Funzione in `src/lib/api.ts`, hook in `src/lib/query.ts` con chiave in `chiavi`.
