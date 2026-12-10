---
name: Finanze
description: I conti personali su una griglia svizzera, offline e senza account.
colors:
  paper: "oklch(1 0 0)"
  ink: "oklch(0.16 0 0)"
  ink-foreground: "oklch(0.985 0 0)"
  stone: "oklch(0.965 0.003 85)"
  stone-hover: "oklch(0.93 0.003 85)"
  muted: "oklch(0.965 0.002 85)"
  muted-ink: "oklch(0.5 0 0)"
  hairline: "oklch(0.925 0.002 85)"
  input-stroke: "oklch(0.88 0.002 85)"
  ring: "oklch(0.708 0 0)"
  entrata: "oklch(0.527 0.154 150.069)"
  uscita: "oklch(0.505 0.213 27.518)"
  destructive: "oklch(0.577 0.245 27.325)"
  paper-dark: "oklch(0.145 0 0)"
  ink-dark: "oklch(0.985 0 0)"
  primary-dark: "oklch(0.922 0 0)"
  primary-foreground-dark: "oklch(0.205 0 0)"
  stone-dark: "oklch(0.185 0 0)"
  muted-dark: "oklch(0.269 0 0)"
  muted-ink-dark: "oklch(0.708 0 0)"
  popover-dark: "oklch(0.205 0 0)"
  hairline-dark: "oklch(1 0 0 / 10%)"
  input-stroke-dark: "oklch(1 0 0 / 15%)"
  ring-dark: "oklch(0.556 0 0)"
  entrata-dark: "oklch(0.76 0.14 152)"
  uscita-dark: "oklch(0.72 0.14 24)"
  destructive-dark: "oklch(0.704 0.191 22.216)"
typography:
  display:
    fontFamily: "Geist Variable, sans-serif"
    fontSize: "4rem"
    fontWeight: 600
    lineHeight: 1
    letterSpacing: "-0.04em"
  headline:
    fontFamily: "Geist Variable, sans-serif"
    fontSize: "1.75rem"
    fontWeight: 600
    lineHeight: "2.125rem"
    letterSpacing: "-0.025em"
  title:
    fontFamily: "Geist Variable, sans-serif"
    fontSize: "1.25rem"
    fontWeight: 600
    lineHeight: "1.75rem"
    fontFeature: "tnum"
  section:
    fontFamily: "Geist Variable, sans-serif"
    fontSize: "1rem"
    fontWeight: 600
    lineHeight: "1.5rem"
  body:
    fontFamily: "Geist Variable, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: "1.25rem"
  label:
    fontFamily: "Geist Variable, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 500
    lineHeight: "1rem"
rounded:
  md: "4.8px"
  lg: "6px"
  xl: "8.4px"
spacing:
  row: "8px"
  cell: "12px"
  stack: "32px"
  totals: "40px"
  margin-sm: "32px"
  margin-md: "48px"
  margin-lg: "80px"
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.ink-foreground}"
    typography: "{typography.body}"
    rounded: "{rounded.lg}"
    height: "32px"
    padding: "0 10px"
  button-outline:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.lg}"
    height: "32px"
    padding: "0 10px"
  button-ghost-row:
    textColor: "{colors.muted-ink}"
    rounded: "{rounded.md}"
    height: "28px"
    padding: "0 10px"
  button-ghost-row-hover:
    backgroundColor: "{colors.muted}"
    textColor: "{colors.ink}"
  input:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.lg}"
    height: "32px"
    padding: "4px 10px"
  filter-text:
    textColor: "{colors.muted-ink}"
    typography: "{typography.body}"
    height: "32px"
    padding: "4px 32px 4px 6px"
  filter-text-chosen:
    textColor: "{colors.ink}"
  nav-item:
    textColor: "{colors.muted-ink}"
    typography: "{typography.body}"
    height: "36px"
    padding: "0 24px"
  nav-item-active:
    textColor: "{colors.ink}"
  table-header:
    textColor: "{colors.muted-ink}"
    typography: "{typography.label}"
    padding: "8px 12px 8px 0"
  table-row:
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    padding: "8px 12px 8px 0"
  table-row-hover:
    backgroundColor: "{colors.muted}"
  period-display:
    textColor: "{colors.ink}"
    typography: "{typography.display}"
  total-amount:
    typography: "{typography.title}"
---

# Design System: Finanze

## Overview

**Creative North Star: "La griglia svizzera dei conti"**

L'ordine viene dalla griglia e dalla scala del testo, non dai contenitori. La pagina è carta bianca su cui l'inchiostro quasi nero disegna titoli, periodi e cifre; un grigio medio porta tutto ciò che è secondario. Nessun riquadro chiuso: la struttura è fatta di allineamenti, di un filetto in inchiostro pieno sotto le intestazioni delle tabelle e di filetti sottili tra le righe. La barra laterale grigio pietra chiaro è l'unica superficie tinta.

La densità resta quella di un registro: le tabelle restano tabelle, a tutta larghezza, con tutti i dati a schermo, ma con più aria tra i blocchi (32px) e righe leggere. Il segno distintivo è il periodo scritto grande, a bandiera sinistra, con i suoi totali allineati alla base sul lato destro: chi apre la pagina legge subito dove si trova, in che periodo e quanto è entrato e uscito.

Il colore è informazione, mai decorazione: verde per le Entrate, rosso per le Uscite, il colore del segno sulle Variazioni. Non esiste un accento di marca. Rifiutati: la dashboard fintech a card, la barra in alto con le tab, una copia di Things, il look da app mobile, troppo colore, meno dati a schermo.

**Key Characteristics:**
- Barra laterale grigio pietra con voci in testo; la voce attiva ha un filo d'inchiostro da 2px.
- Titolo di pagina da 28px con icona da 28px che, da 1024px, sporge nel margine.
- Periodo da 64px (-0.04em) a bandiera sinistra, totali a bandiera destra allineati alla base.
- Tabelle senza card: filetto in inchiostro sotto le intestazioni, filetti sottili tra le righe.
- Filtri letti come testo; azioni di riga in grigio finché la riga non ha hover o focus.
- Tema chiaro e scuro con gli stessi ruoli.

## Colors

Una scala di neutri appena caldi (tinta 85, croma quasi nulla) più due colori di stato riservati agli importi.

### Primary
- **Inchiostro** (`ink`): titoli, periodo, cifre di Saldo e Patrimonio netto, testo delle celle, filetto sotto le intestazioni, filo della voce attiva, pulsante primario («Aggiungi»). In scuro diventa quasi bianco (`ink-dark`), e il pulsante primario usa `primary-dark` su `primary-foreground-dark`.

### Secondary
- **Verde Entrata** (`entrata` / `entrata-dark`): importi delle Entrate, totale Entrate, Attività del Patrimonio, Variazioni positive, barre piene delle Entrate nel grafico, segno «+» e voce «Entrata» dell'interruttore Tipo.

### Tertiary
- **Rosso Uscita** (`uscita` / `uscita-dark`): importi delle Uscite, totale Uscite, Passività, Variazioni negative (per le Passività il colore si inverte: un debito che cresce è rosso), barre tratteggiate delle Uscite, segno «−» e voce «Uscita» dell'interruttore.
- **Rosso distruttivo** (`destructive` / `destructive-dark`): solo errori di campo e il pulsante «Elimina» della conferma in riga, su un fondo tinto al 10%. Mai su importi.

### Neutral
- **Carta** (`paper` / `paper-dark`): fondo della pagina e delle celle fisse delle tabelle.
- **Pietra** (`stone` / `stone-dark`): fondo della barra laterale, l'unica superficie tinta. `stone-hover` è il suo stato di passaggio.
- **Grigio di lavoro** (`muted` / `muted-dark`): hover delle righe (al 30–40%), hover dei pulsanti ghost, pozzetto dei controlli segmentati, fascia del lato nella tabella del Patrimonio.
- **Grigio medio** (`muted-ink` / `muted-ink-dark`): etichette dei totali, intestazioni delle tabelle, dettaglio sotto il periodo, filtri al valore predefinito, azioni di riga a riposo, voci laterali non attive, assi dei grafici e linea del Patrimonio netto.
- **Filetto** (`hairline` / `hairline-dark`): filetti tra le righe, griglia orizzontale dei grafici, bordo dei popover.
- **Tratto dei campi** (`input-stroke` / `input-stroke-dark`): bordo di input e select con bordo.
- **Anello** (`ring` / `ring-dark`): anello di focus al 50% e lampo della riga appena salvata (al 25%).

### Named Rules
**The Amounts-Only Rule.** Il colore compare solo su importi e su ciò che dichiara il Tipo di un importo (segno, interruttore, legenda). Saldo e Patrimonio netto restano in inchiostro col loro segno; solo le Variazioni prendono il colore del segno.

**The No Accent Rule.** Non c'è un colore di marca. Selezione, voce attiva e pulsante primario sono in inchiostro.

**The Neutral Container Rule.** Pozzetti, fasce e contenitori senza stato usano solo `muted`, `stone` o `paper`; mai verde, rosso o distruttivo.

## Typography

**Display Font:** Geist Variable (con sans-serif)
**Body Font:** Geist Variable (con sans-serif)

**Character:** Un solo grottesco in tre pesi (400, 500, 600). La gerarchia viene dal salto di scala tra il periodo da 64px e il corpo da 14px, non da famiglie diverse; tutte le cifre usano numeri tabulari.

### Hierarchy
- **Display** (600, 64px da 1024px e 48px sotto, interlinea 1, -0.04em): solo il periodo di `PeriodoETotali` («2026», «Dicembre»).
- **Headline** (600, 28px/34px, -0.025em): titolo di pagina (`h1`), sempre preceduto dall'icona della pagina.
- **Title** (600, 20px/28px, tabulare): cifre dei totali accanto al periodo.
- **Section** (600, 16px): titoli di sezione come «Nuovo movimento»; 14px semibold per le didascalie dei grafici.
- **Body** (400, 14px/20px): celle, campi, voci della barra laterale, filtri. Importi delle tabelle in 500.
- **Label** (500, 12px/16px, grigio medio): intestazioni di colonna, etichette dei totali, note di variazione, legende.

### Named Rules
**The Scale Not Boxes Rule.** Per separare livelli si cambia corpo o peso, non si aggiunge un contenitore.

**The Tabular Figures Rule.** Ogni cifra in tabella, totale o variazione usa numeri tabulari e si allinea a destra.

## Layout

Barra laterale fissa (alta quanto la finestra) più contenuto con larghezza massima di 72rem (1152px), allineato a sinistra. Il blocco periodo-totali usa una griglia di 12 colonne da 768px: periodo sulle colonne 1–5, totali sulle 6–12, allineati alla base, gap 24px; tra i totali 40px.

- **Da 1280px:** barra laterale 240px, margini laterali 80px.
- **1024–1279px:** barra laterale 208px, margini 48px, per non perdere dati a schermo.
- **Sotto 1024px:** barra ridotta a colonna di icone da 56px (i nomi restano per lo screen reader e nel tooltip), margini 32px; l'icona del titolo rientra nel flusso.
- **Da 1024px** l'icona del titolo sporge nel margine (-40px), così il titolo si allinea al bordo del contenuto.
- **Da 1536px** il bordo destro del Saldo coincide con quello della colonna Importo del Registro (i totali rientrano della larghezza della colonna Azioni, 224px); più stretto i totali chiudono sul bordo del contenuto.
- **Sotto circa 1024px di contenuto** la tabella dei Movimenti (larghezza minima 56rem, 896px) scorre in orizzontale invece di stringere la Descrizione.

Ritmo: 40px sopra il titolo, 32px tra i blocchi della pagina, 12px tra filtri e tabella, 96px di fondo. Righe di tabella con 8px sopra e sotto (10px nel Riepilogo), 12px tra le colonne.

## Elevation & Depth

Il contenuto è piatto: la profondità si legge da filetti e allineamenti. Le ombre esistono solo su ciò che galleggia sopra la pagina o su uno stato selezionato.

### Shadow Vocabulary
- **Selezione segmentata** (`box-shadow: 0 1px 2px 0 rgb(0 0 0 / 0.05)`): la voce scelta nell'interruttore Tipo e nelle tab Mese / Trimestre.
- **Tooltip del grafico** (`box-shadow: 0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1)`).
- **Popover e menu** (`box-shadow: 0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)`): combobox, menu a tendina, popover.

### Named Rules
**The Flat Page Rule.** Nulla nel flusso della pagina ha ombra. Un'ombra significa «sopra la pagina» o «scelto».

## Shapes

Angoli piccoli solo sui controlli: 6px su pulsanti, campi, select con bordo e popover; 4.8px su pulsanti piccoli e voci dei menu; 8.4px sui dialog. Il contenuto (tabelle, totali, grafici) non ha né angoli né bordi chiusi: solo filetti orizzontali da 1px, il filetto sotto le intestazioni in inchiostro pieno, il totale annuo del Riepilogo con un filetto superiore da 2px in inchiostro. I fili di selezione (voce laterale, tab a linea) sono larghi 2px e squadrati.

## Components

### Buttons
Sobri e piccoli; il testo fa il lavoro.
- **Shape:** angoli da 6px (4.8px in taglia piccola), alti 32px (28px piccoli).
- **Primary:** inchiostro su carta, 14px medium, 10px di padding orizzontale; hover all'80% d'inchiostro. Uno per pagina al massimo («Aggiungi»).
- **Outline:** carta con filetto, per azioni secondarie a livello di pagina («Espandi tutto», «Riprova»).
- **Ghost:** solo testo; hover su `muted`. Usato per azioni di riga e «Azzera filtri».
- **Destructive:** testo rosso distruttivo su fondo tinto al 10%, solo nella conferma «Eliminare? [Elimina] [Annulla]».
- **Focus:** anello da 3px in `ring` al 50%.

### Inputs / Fields
- **Style:** filetto `input-stroke`, fondo trasparente, 6px, 32px di altezza, 14px; etichetta sopra in 14px medium, «(facoltativo)» in grigio.
- **Focus:** bordo `ring` più anello da 3px al 50%.
- **Error:** bordo distruttivo e anello distruttivo al 20%.
- **Interruttore Tipo:** pozzetto `muted` con filetto, voce scelta su carta con ombra minima e colore del Tipo.

### Filters (testo)
Le select dei filtri del Registro non hanno bordo né fondo: si leggono come testo seguito da una freccia. Al valore predefinito sono grigie, al valore scelto in inchiostro semibold. «Azzera filtri» compare solo con filtri attivi.

### Navigation
- **Barra laterale:** fondo pietra; nome dell'app in 16px semibold in alto, poi Registro, Riepilogo annuale, Patrimonio; Impostazioni, tema e altre azioni in fondo.
- **Voce:** alta 36px, icona da 16px e nome in 14px, grigio medio; hover in inchiostro.
- **Attiva:** inchiostro semibold con un filo verticale d'inchiostro da 2px sul bordo sinistro, rientrato di 8px sopra e sotto. Nessun fondo.
- **Tab a linea (Impostazioni):** stesso principio, filo da 2px sotto la voce attiva su un filetto di base.

### Tables
- **Intestazioni:** 12px medium, grigio medio, filetto d'inchiostro sotto; la colonna ordinata è in inchiostro con la freccia del verso, le altre mostrano la freccia solo a hover o focus.
- **Righe:** filetti sottili, nessun fondo alternato; hover al 40% di `muted`. Importi a destra, tabulari, nel colore del Tipo.
- **Azioni di riga:** «Modifica · Duplica · Elimina» in testo grigio, in inchiostro quando la riga ha hover o focus; colonna Azioni larga 224px con 16px di rientro sinistro.
- **Larghezza:** la tabella dei Movimenti ha larghezza minima 56rem (896px) e colonne fisse; sotto quella misura scorre in orizzontale nel suo contenitore, senza comprimere le colonne.
- **Riga appena salvata:** lampo di `ring` al 25% che sfuma in 1.6s (solo colore, valido anche con «riduci movimento»).
- **Colonne fisse** su fondo carta nelle tabelle che scorrono in orizzontale (Riepilogo, Patrimonio).

### Periodo e totali (signature)
Il periodo in display a sinistra, sotto il dettaglio in 14px grigio («10 movimenti», filtri attivi). A destra i totali come elenco di definizioni: etichetta 12px grigia, cifra 20px semibold tabulare, nota facoltativa in 12px su due righe (la cifra della Variazione colorata, poi «rispetto a …» a capo). I totali restano su una riga accanto al periodo. Tutto allineato alla base e a bandiera destra.

### Charts
Griglia orizzontale in `hairline`, assi e etichette in grigio medio 12px. Entrate in barre piene verdi, Uscite in barre tratteggiate rosse (il tratteggio dice il Tipo anche senza colore). L'andamento del Patrimonio netto è una linea grigia da 2px: neutro, come il netto in tabella.

## Do's and Don'ts

### Do:
- **Do** apri ogni pagina con l'icona da 28px e il titolo da 28px, e mostra il periodo con `PeriodoETotali` quando la pagina ha totali.
- **Do** separa i blocchi con 32px di spazio e le righe con filetti da 1px; usa il filetto d'inchiostro solo sotto le intestazioni.
- **Do** colora solo gli importi: verde Entrata, rosso Uscita, colore del segno sulle Variazioni; Saldo e Patrimonio netto in inchiostro col segno.
- **Do** segna la selezione con un filo d'inchiostro da 2px, mai con un fondo colorato.
- **Do** tieni a riposo in grigio le azioni ripetute su ogni riga e portale in inchiostro a hover o focus.
- **Do** usa numeri tabulari allineati a destra per ogni cifra.
- **Do** verifica ogni nuova schermata in chiaro e in scuro: i ruoli sono gli stessi.

### Don't:
- **Don't** aggiungere un elemento visivo (riquadro, bordo, fondo, divisore, icona, badge, ombra) che non porti né un'informazione né un'azione.
- **Don't** mettere colori di stato o di marca su contenitori decorativi: pozzetti e fasce usano solo token neutri.
- **Don't** racchiudere tabelle, totali o grafici in card con bordo, ombra o angoli arrotondati.
- **Don't** introdurre un colore d'accento o colorare Saldo e Patrimonio netto.
- **Don't** spostare la navigazione in una barra in alto con le tab.
- **Don't** ridurre i dati a schermo o le colonne per guadagnare aria: l'aria va tra i blocchi, non dentro le tabelle.
- **Don't** imitare Things né adottare un look da app mobile.
- **Don't** mettere ombre su elementi nel flusso della pagina, tranne l'ombra minima della voce scelta in un controllo segmentato.
