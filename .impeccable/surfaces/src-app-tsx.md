---
version: 1
slug: "src-app-tsx"
primary_target: "src/App.tsx"
related_targets: ["src/pages/Registro.tsx","src/pages/RiepilogoAnnuale.tsx","src/pages/Patrimonio.tsx","src/pages/Impostazioni.tsx","src/index.css"]
---

# Shell dell'app e design di base

Scope: shell (navigazione), pagine Registro, Riepilogo annuale, Patrimonio, Impostazioni; token globali. Mode: Operate.
Audience e compito: persona che fa i conti una volta al mese, su desktop, con mouse e tastiera. Inserisce Movimenti a blocchi, aggiorna il Patrimonio, legge i totali.
Vincoli dell'utente: barra laterale al posto della barra in alto; titolo di pagina con icona; più aria; le tabelle restano tabelle, più leggere. Da evitare: copia di Things, meno dati a schermo, look mobile, troppo colore.
Riferimento di finitura (non di mondo): Things 3.

## Direction contract

THESIS: L'ordine viene dalla griglia e dalla scala del testo, non dai contenitori. Rifiuta la dashboard fintech a card e la barra in alto con le tab.

OWN-WORLD: Stile tipografico svizzero. Carta bianca, barra laterale grigio pietra chiaro, inchiostro quasi nero, grigio medio per il testo secondario. L'unico colore è verde/rosso sugli importi. Geist in due pesi. Nessun riquadro chiuso: solo filetti orizzontali da 1px, il filetto sotto le intestazioni in inchiostro pieno. La voce attiva ha un filo verticale nero da 2px. Angoli piccoli (6px) solo sui controlli.

STORY: Chi apre l'app vede subito in che pagina e in che periodo si trova e quanto è entrato e uscito. Poi inserisce o corregge Movimenti senza cambiare contesto.

FIRST VIEWPORT: Barra laterale da 240px: nome dell'app, poi Registro, Riepilogo annuale, Patrimonio; Impostazioni in fondo. Contenuto su una griglia di 12 colonne con margini di 80px. Riga del titolo: icona da 28px, titolo da 28px, azione primaria a destra. Sotto, il periodo scritto grande (64px, a bandiera) sulle colonne 1–6 e i totali sulle colonne 7–12, allineati alla base. Poi filtri in testo e tabella a tutta larghezza.

FORM: Stile tipografico svizzero, giro prudente, prima delle mie tre direzioni familiari. seed:b5b5433f88c70efb. Mossa distintiva: il periodo come titolo a bandiera grande, allineato alla stessa griglia di totali e colonne della tabella.

ADAPTATIONS (dopo la revisione): sotto 1280px la barra laterale è 208px e i margini 48px (32px sotto 1024px), per non mostrare meno dati a schermo. Da 1024px l'icona del titolo sporge nel margine. Il bordo destro di Saldo coincide con quello di Importo solo da 1536px: più stretto, i tre importi accanto al periodo non ci stanno insieme alla colonna Azioni. Lacuna accettata dall'utente il 2026-12-10 («va bene, lascialo così»): sotto 1536px totali e tabella non condividono la griglia, per lasciare la larghezza a Descrizione.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
