# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

App desktop Tauri v2: l'interfaccia è web (React) dentro la webview di macOS, Windows e Linux. Il linguaggio di design non è nativo per sistema operativo; contano però le convenzioni desktop già presenti (menu nativo **File**, scorciatoia ⌘, / Ctrl+, per le Impostazioni).

## Users

Pubblico generico: persone che installano Finanze sul proprio computer per tenere da sole i conti personali. Non hanno un account e non condividono i dati con nessuno. Non si può dare per scontato che conoscano il glossario dell'app.

Situazione tipica: una **sessione mensile** a inizio o fine mese. In quella sessione registrano i Movimenti a blocchi, aggiornano i Valori del Patrimonio (spesso con «Copia dal mese precedente») e controllano totali e andamento.

## Product Purpose

Finanze registra Entrate e Uscite, ne mostra il Riepilogo annuale e tiene traccia del Patrimonio personale mese per mese. Successo: in una sessione mensile la persona inserisce i dati senza attrito e capisce subito dove sono andati i soldi e come cambia il Patrimonio netto.

## Positioning

- **Dati solo locali.** Funziona offline. I dati stanno in un file SQLite sul computer: nessun account, nessun cloud, nessuna sincronizzazione.
- **Modello rigoroso.** Regole di dominio precise invece della libertà di un foglio di calcolo: ogni Categoria appartiene a un solo Tipo; gli importi sono sempre positivi (un rimborso è un'Entrata); nel Patrimonio una cella vuota non vale zero.
- **Patrimonio separato dai Movimenti.** Il Patrimonio fotografa uno stato mensile di Attività e Passività; i Movimenti registrano denaro che passa. I due mondi non si mescolano.
- **Niente budgeting.** L'app registra e mostra. Non impone budget, obiettivi o consigli.

## Operating Context

- Tre pagine: **Registro** (inserimento e consultazione dei Movimenti, filtri nell'URL, modifica in riga), **Riepilogo annuale** (totali mensili per Categoria, totali annui per Conto, Statistiche mensili), **Patrimonio** (Voci patrimoniali, Valori mensili, Vista Mese / Trimestre, riquadri riassuntivi).
- **Impostazioni** con Categorie, Conti e Categorie patrimoniali: aggiungere, rinominare, archiviare, riattivare, riassegnare, eliminare.
- **Backup** come copia del file SQLite: l'import sostituisce tutti i dati, con «Annulla» sul toast subito dopo (`docs/adr/0003-backup-come-copia-sqlite-che-sostituisce-i-dati.md`).
- Tema chiaro e scuro.

## Capabilities and Constraints

- Stack fissato da `docs/adr/0002-stack-tauri-react-rusqlite.md`: Tauri v2, React + TypeScript, Tailwind + shadcn/ui su primitive Base UI, recharts per i grafici, Sonner per i toast. Le regole di dominio vivono in Rust (`core`); il frontend ripete le validazioni solo per il feedback.
- Terminologia vincolante: `GLOSSARY.md`. Usare i termini lì definiti ed evitare quelli marcati «Da evitare» (es. «Conto», non «account»).
- Lingua e valuta: oggi solo italiano e solo euro. Multilingua e multi-valuta sono previsti in futuro: il lavoro nuovo non deve precluderli (niente testi o formati monetari cablati dove si possono centralizzare).
- Un Conto non ha saldo: l'app non calcola quanto denaro c'è su un Conto.
- I Valori mensili del Patrimonio non si riportano da soli (`docs/adr/0004-valori-mensili-senza-riporto.md`).

## Evidence on Hand

- Documentazione d'uso reale: `README.md`, `GLOSSARY.md`, `docs/adr/`, `docs/architettura/`.
- Nessuna testimonianza, recensione, numero di utenti, sito o materiale di marketing. Non inventarli.

## Product Principles

1. **I dati sono della persona.** Nessuna funzione presuppone rete, account o servizi esterni.
2. **Il dominio decide.** L'interfaccia rispecchia le regole e il glossario; non le aggira per comodità.
3. **Pensata per la sessione mensile.** Inserire a blocchi e leggere i totali deve essere rapido e ripetibile.
4. **Mostrare, non giudicare.** Numeri chiari e confrontabili, senza budget, punteggi o consigli.
5. **Capibile senza manuale.** Il pubblico è generico: termini e stati (parziale, archiviato, chiuso) si spiegano da soli nell'interfaccia.

## Accessibility & Inclusion

Requisito: **WCAG 2.2 AA**. Contrasto conforme in tema chiaro e scuro; uso completo da tastiera (incluse tabelle con modifica in riga); supporto screen reader per tabelle e grafici; rispetto di `prefers-reduced-motion`.
