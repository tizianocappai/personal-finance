# Architettura

Come è fatto il codice e dove si tocca per aggiungere qualcosa. Il perché delle scelte di stack sta in `docs/adr/0002-stack-tauri-react-rusqlite.md`.

## Moduli

- `core/`: crate `pf-core` (lib `pf_core`), tutto il dominio, nessuna dipendenza da Tauri. Non si chiama `core` perché collide con il crate built-in di Rust.
- `src-tauri/`: app Tauri. Ogni comando delega a `Finanze` in una riga.
- `src/`: frontend React. `src/bindings/` è generato da ts-rs: si rigenera con `cargo test` (o `pnpm bindings`) e si committa.

## core

- Facciata unica `Finanze` in `core/src/lib.rs`: possiede la connessione, si apre con `Finanze::apri(path)` o `Finanze::in_memoria()`. Ogni operazione è un `pub fn` che delega a una funzione del modulo di area (`categoria.rs`, `conto.rs`, `movimento.rs`, `riepilogo.rs`, `categoria_patrimoniale.rs`, `voce_patrimoniale.rs`, `valore.rs`, `patrimonio.rs`).
- Scritture dentro `self.conn.transaction()`.
- Migrazioni: `MIGRAZIONI` in `core/src/schema.rs`, indice + 1 = `PRAGMA user_version`. Una migrazione già rilasciata non si modifica: se ne aggiunge una in coda. Il seed delle Categorie predefinite sta nella migrazione 1.
- Patrimonio (migrazione 4, ADR 0004): tabelle `categoria_patrimoniale` (con le predefinite), `voce_patrimoniale` e `valore`, senza legami con Movimenti, Categorie o Conti. Il lato (`Lato`: Attività / Passività) sta solo sulla Categoria patrimoniale e nessuna operazione lo cambia (come il Tipo, ADR 0001). Il nome di una Categoria patrimoniale è unico tra entrambi i lati; quello di una Voce patrimoniale è unico tra tutte le Voci, chiuse comprese. Una Categoria patrimoniale con Voci non si elimina e con Voci aperte non si archivia; nessuna Voce nuova in una Categoria archiviata.
- Valori (`core/src/valore.rs`): `imposta_valore` (crea o sovrascrive; testo digitato letto con le regole di `Importo::da_testo` ma zero ammesso; negativo → `ValoreNegativo`, mese fuori 1–12 → `MeseNonValido`) e `cancella_valore`. Nessuna riga = mese vuoto, che non vale zero (ADR 0004). Una Voce chiusa accetta Valori.
- `patrimonio_annuale(anno)` (`core/src/patrimonio.rs`) è l'unica fonte della pagina Patrimonio: `periodi` (le colonne, con il `netto` di ognuno) e `lati` (con i `totali`) → `categorie` (con i `subtotali`) → `voci` (con i `valori`) (le righe; Categorie solo con almeno una Voce mostrata, Voci aperte o chiuse con Valori nell'anno, in ordine alfabetico). Ogni vettore per periodo è allineato a `periodi`; `None` = nessun Valore. Somme e netto sono `GROUP BY` in SQL, una funzione per aggregato, collocate nel periodo con `indice_periodo` (il mese di riferimento). I ticket successivi estendono questo modello (parziale, copia, vista Trimestre, recap), non aggiungono letture parallele. `anni_disponibili_patrimonio` dà gli anni con Valori più il corrente e quello mostrato.
- Netto parziale e mesi futuri: `patrimonio_annuale` riceve anche `anno_corrente` e `mese_corrente` (la data locale, decisa dal frontend in `usePatrimonioAnnuale` e parte della query key): i test sono deterministici. Un periodo il cui mese di riferimento viene dopo il mese corrente è futuro: `netto` assente, `parziale` falso, `vociMancanti` vuoto (i Valori restano visibili). Negli altri periodi `vociMancanti` elenca, nell'ordine della tabella, le Voci mostrate senza Valore nel mese di riferimento che esistono già: una Voce esiste dal mese del suo primo Valore (anche di un anno precedente) in poi, senza Valori non esiste mai. `parziale` = elenco non vuoto, anche se il periodo non ha alcun Valore (netto assente). Pipeline: `netti` → `senza_futuri` → `parziali`.
- Il DB garantisce la coerenza Tipo-Categoria con la FK composta `movimento(categoria_id, tipo) → categoria(id, tipo)`.
- `nome_chiave` (trim + minuscole) si calcola in Rust: `lower()` di SQLite tratta solo l'ASCII.
- Ordine stabile dei Movimenti: `data DESC, id DESC`. È anche l'ordine predefinito del Registro; l'ordinamento per colonna si fa sul client (`src/lib/ordinamento.ts`).
- Errori: `Errore` (messaggio in italiano) e `CodiceErrore` (codice stabile) in `core/src/errore.rs`. Una nuova variante va in entrambi e in `Errore::codice()`. Verso il frontend arriva come `ErroreApp { codice, messaggio }`.
- Struct con nomi composti che attraversano Tauri: `#[serde(rename_all = "camelCase")]`.

## Aggiungere un'operazione

1. Test in `core/tests/<area>.rs` su `Finanze::in_memoria()`, solo API pubblica. Eccezione: il Backup si testa su file temporanei (`Finanze::apri` in una cartella `tempfile`) e fixture in `core/tests/fixtures/`.
2. `pub fn` su `Finanze`; i tipi pubblici nuovi con `#[derive(Serialize, Deserialize, TS)] #[ts(export)]`, riesportati da `lib.rs`.
3. Comando in `src-tauri/src/lib.rs` e voce in `generate_handler![...]`. Gli argomenti arrivano in camelCase.
4. `cargo test`, poi commit dei nuovi `src/bindings/*.ts`.
5. Funzione in `src/lib/api.ts`, hook in `src/lib/query.ts` con chiave in `chiavi`.

## Frontend

- Tre tab, **Registro | Riepilogo annuale | Patrimonio** (`src/App.tsx`, HashRouter). Categorie e Conti si gestiscono nella modale **Impostazioni** (`src/components/impostazioni/Impostazioni.tsx`), non in una pagina: tab «Categorie» (`src/components/categorie/TabCategorie.tsx`), «Conti» (`src/components/conti/TabConti.tsx`) e «Patrimonio» (`src/components/patrimonio/TabPatrimonio.tsx`, Categorie patrimoniali divise per lato), si apre sempre su «Categorie». È montata una volta in `App` e il suo stato aperto sta in `src/lib/impostazioni.ts` (`apriImpostazioni()`): la aprono il pulsante «Impostazioni» del Registro e la voce del menu nativo «Impostazioni…» (⌘,, evento `menu-impostazioni`) da qualunque pagina. Un tab con form di riga (rinomina, riassegnazione) li segnala con `onFormRiga`, così Esc chiude solo il form e non la modale. La rinomina inline di Categoria, Conto e Categoria patrimoniale usa lo stesso `FormRinomina` (`src/components/impostazioni/FormRinomina.tsx`).
- Menu nativo: costruito in `src-tauri/src/lib.rs` dal menu di default di Tauri; ogni voce aggiunta ha una costante `MENU_*` in `VOCI_MENU` ed emette l'evento con lo stesso nome, tipizzato in `EventoMenu` (`src/lib/menuNativo.ts`), che lo inoltra alla stessa funzione dei pulsanti dell'app.
- I filtri del Registro vivono nell'URL: per aprirlo già filtrato usa `percorsoRegistro({ anno, mese, tipo, categoriaId, conto })` da `src/lib/filtro.ts`. L'anno del Riepilogo è `#/riepilogo?anno=`; i suoi importi cliccabili (`ImportoCliccabile`) aprono il Registro con l'etichetta di `etichettaDestinazione` (Conto compreso) per la barra «Dal Riepilogo annuale».
- Il Patrimonio è `#/patrimonio?anno=` (`useAnnoPatrimonio` in `src/lib/patrimonio.ts`: cambiare anno conserva gli altri parametri) e riusa `SceltaAnno` del Riepilogo. Pagina `src/pages/Patrimonio.tsx`, tabella `src/components/patrimonio/TabellaPatrimonio.tsx` (prima colonna `sticky`, mesi in scorrimento orizzontale; le righe che occupano tutta la larghezza usano `CellaFissa`). «+ Aggiungi voce» (`FormAggiungiVoce`) sta in fondo a ogni Categoria non archiviata (solo nome) e nell'intestazione di ogni lato (nome + Categoria attiva del lato); uno solo aperto alla volta. Ogni cella di Valore è una `CellaValore`: un solo clic apre il campo (diverso dal doppio clic del Registro: qui le celle sono l'elemento interattivo), Invio o uscita dal campo salva, Esc annulla, campo vuoto cancella il Valore (`useSalvaValore` sceglie `cancella_valore` o `imposta_valore`). Validazione client con `interpretaValore` (`src/lib/formato.ts`), stessi testi di `core`. Vuoto è un trattino tenue, zero è «0,00». Sotto ogni Categoria il subtotale, in fondo a ogni lato il totale (`text-entrata` / `text-uscita` con l'etichetta «Totale …», Passività positive), nel `<tfoot>` il Patrimonio netto, l'unico con il segno.
- Sotto il netto di un periodo parziale c'è `AvvisoParziale` (`src/components/patrimonio/AvvisoParziale.tsx`): bottone «parziale» con icona (non solo colore), raggiungibile con Tab, che apre un `Popover` (shadcn, Base UI) con l'elenco delle Voci mancanti.
- L'ordinamento della tabella del Registro vive nell'URL accanto ai filtri (`ordina`, `verso`, solo se diverso dal predefinito). Cambiare o azzerare i filtri lo conserva; `percorsoRegistro` apre sempre l'ordine predefinito.
- Dati con TanStack Query. Le chiavi dei Movimenti hanno prefisso `chiavi.movimenti`: ogni scrittura di Movimento invalida `chiavi.movimenti`, `chiavi.categorie` **e** `chiavi.conti` (Categoria e Conto portano il conteggio dei Movimenti). Le chiavi del Patrimonio hanno prefisso `chiavi.patrimonio`: ogni scrittura del Patrimonio invalida tutto il prefisso e nient'altro; le scritture dei Movimenti non lo toccano.
- Se il successo di una mutation può smontare il componente (la riga sparisce dopo il refetch), usa `mutateAsync().then(...)`: TanStack salta le callback di `mutate` dopo l'unmount.
- Formattazione e parsing degli importi solo in `src/lib/formato.ts` (`Intl.NumberFormat('it-IT', …, useGrouping: 'always')`: senza, `it-IT` non raggruppa i numeri a 4 cifre).
- Le validazioni in `src/lib/movimento.ts` ripetono quelle di `core` solo per il feedback immediato, con gli stessi testi.
- Logica condivisa dei form di Movimento: `src/components/movimenti/formMovimento.tsx`, compreso il select «Conto» (`CampoConto`).
- Nel Registro un Movimento si modifica in tre modi, tutti su `useFormMovimento`: riga intera («Modifica», `RigaModificaMovimento`), una cella col doppio clic (`CellaInModifica`: Invio o uscita dal campo salva, Esc annulla; il Tipo solo dalla riga intera) e, per il nuovo, la card `NuovoMovimento`. La riga appena salvata si evidenzia: `avvisaSalvato` chiama `evidenziaMovimento` (`src/lib/evidenza.ts`), la tabella la legge. `evidenza.ts` ha un canale per tabella con lo stesso meccanismo (`data-evidenziato` + animazione `evidenzia-riga`, poi la `fine…` del canale): Movimenti del Registro e celle del Patrimonio (`evidenziaValore(chiaveCella(voce, anno, mese))`, `useCellaEvidenziata`).
- «Duplica» (`AzioniMovimento`) chiama `duplica_movimento` di `core`: copia identica con nuovo id, con le regole di un nuovo Movimento (Categoria e Conto attivi); la copia si evidenzia come una riga salvata.
- Colori degli importi: token `text-entrata` / `text-uscita` in `src/index.css`, sempre accompagnati da segno o etichetta.
- Tema: `src/lib/tema.ts`, classe `dark` su `<html>`.
- Backup: i flussi UI (dialog di file, comando, toast) stanno in `src/lib/backup.ts`, unico punto chiamato da ogni ingresso (menu «⋯» `src/components/MenuAltreAzioni.tsx`; menu nativo File, costruito in `src-tauri/src/lib.rs` dal menu di default di Tauri: ogni voce emette un evento che `src/lib/menuNativo.ts` inoltra alla stessa funzione). I dialog di file usano `tauri-plugin-dialog`: ogni permesso nuovo va in `src-tauri/capabilities/default.json`. «Importa backup…» si avvia con `chiediImportBackup()`, che apre la conferma `ConfermaImportBackup` (montata una volta in `App`). Dopo una sostituzione dei dati `datiSostituiti()` fa rimontare le pagine (chiave `useGenerazioneDati()` su `<Routes>`: dialog e form chiusi), torna a `#/registro` senza filtri e invalida tutte le query.
- Import in `core` (`core/src/backup.rs`): valida il file (`application_id` della migrazione 2, o lo schema per i Backup della versione 1; `user_version` non più recente), lo copia e lo migra accanto al database, poi chiude la connessione, rinomina la copia sul file dei dati e la riapre. Fixture di test in `core/tests/fixtures/`.
- Il Backup è il database intero (ADR 0003): ogni tabella nuova, come quelle del Patrimonio (Categorie patrimoniali, Voci anche chiuse, Valori), ci entra senza toccare `backup.rs`, e l'import la sostituisce come il resto. Un Backup di una versione precedente riceve le migrazioni mancanti: per uno senza la migrazione 4 il Patrimonio risulta vuoto con le Categorie patrimoniali predefinite. Lato UI basta che le pagine nuove stiano sotto `<Routes>` e le loro query sotto `queryClient`: il rimontaggio chiude i form di cella aperti e l'invalidazione rilegge il Patrimonio. Una tabella nuova va coperta da un test di export/import in `core/tests/backup.rs`.

## shadcn/ui

Stile `base-nova` su Base UI: si usa `render={<Button …/>}` al posto di `asChild`. Dopo ogni `pnpm dlx shadcn@4.23.0 add <nome> -y`:

1. `pnpm remove cn` (shadcn lo reinstalla);
2. negli import dei nuovi file sostituisci `from "cn"` con `from "@/lib/utils"`;
3. traduci in italiano le stringhe inglesi.

`pnpm lint` fallisce finché i passi 1–2 non sono fatti.
