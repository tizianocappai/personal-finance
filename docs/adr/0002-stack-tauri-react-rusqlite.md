# Stack: Tauri v2 + React, dominio in Rust, SQLite con rusqlite

L'app è una shell Tauri v2 con UI in React + TypeScript (Tailwind + shadcn/ui con primitive Base UI), ma tutte le regole del dominio (validazioni, ciclo di vita delle Categorie, aggregazioni del Riepilogo annuale) vivono in Rust, in un crate `core` indipendente da Tauri; il frontend chiama comandi sottili e ripete le validazioni solo per il feedback. I dati stanno in un file SQLite gestito con `rusqlite` (sincrono, `bundled`). Abbiamo preferito Tauri a un framework solo Rust (egui, Slint, Iced) per avere form, date picker e tabelle maturi e un bundler ufficiale, accettando due linguaggi e tre motori web; e `rusqlite` a JSON/RON (atomicità al crash e `GROUP BY` gratis) e a `sqlx`/`diesel` (async e ORM sproporzionati per due entità).

## Consequences

- Il dominio si testa senza UI, con SQLite in memoria.
- I tipi TypeScript dei comandi si generano dalle struct Rust con `ts-rs`, non si scrivono a mano.
- Il file dati non è leggibile a mano: un eventuale export è un'aggiunta futura.
- shadcn/ui si inizializza con Base UI come libreria di primitive, non Radix: i componenti generati (dialog, popover, select, menu) usano Base UI per accessibilità, focus e dismiss.
- Librerie UI di contorno: Sonner per i toast, clsx + cva per le classi, recharts per i grafici del Riepilogo annuale. Il dark mode si gestisce con una classe su `<html>`, senza `next-themes`.
