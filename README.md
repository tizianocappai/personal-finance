# Finanze

App desktop per le finanze personali: registra Entrate e Uscite, ne mostra il Riepilogo annuale e tiene traccia del Patrimonio personale mese per mese. Funziona offline e tiene i dati in un file SQLite sul computer, senza account né cloud.

Stack: Tauri v2, React + TypeScript, dominio in Rust con SQLite (`docs/adr/0002-stack-tauri-react-rusqlite.md`). I termini usati qui sono definiti in `GLOSSARY.md`.

## Requisiti

| Strumento | Versione | Note |
| --- | --- | --- |
| Rust | 1.100.0 | Fissata da `rust-toolchain.toml`: `rustup` la installa al primo `cargo`, con `rustfmt` e `clippy`. |
| Node.js | 24 | La stessa della CI. |
| pnpm | 12.9.1 | Fissata da `packageManager` in `package.json`: `corepack enable` la attiva. |

Dipendenze di sistema di Tauri (vedi i [prerequisiti di Tauri](https://tauri.app/start/prerequisites/)):

- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Microsoft C++ Build Tools e WebView2 (già presente su Windows 10/11 aggiornati).
- **Linux (Debian/Ubuntu)**:

  ```sh
  sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev patchelf
  ```

## Installazione

```sh
git clone https://github.com/tizianocappai/personal-finance.git
cd personal-finance
corepack enable
pnpm install
```

### Avviare in sviluppo

```sh
pnpm tauri dev
```

Avvia Vite su `http://localhost:1420` e apre la finestra dell'app con il ricaricamento automatico. Il primo avvio compila le dipendenze Rust e richiede qualche minuto.

### Creare l'app installabile

```sh
pnpm tauri build
```

Il pacchetto per il sistema operativo corrente (`.app`/`.dmg` su macOS, `.msi`/`.exe` su Windows, `.deb`/`.AppImage`/`.rpm` su Linux) finisce in `target/release/bundle/`.

### Dove stanno i dati

Il database è il file `finanze.sqlite` nella cartella dati dell'app:

- macOS: `~/Library/Application Support/it.tizianocappai.finanze/`
- Windows: `%APPDATA%\it.tizianocappai.finanze\`
- Linux: `~/.local/share/it.tizianocappai.finanze/`

Si crea al primo avvio, con le Categorie e le Categorie patrimoniali predefinite. Per conservarlo o spostarlo su un altro computer usa il Backup (sotto).

## Uso

La barra laterale porta alle tre pagine (**Registro**, **Riepilogo annuale**, **Patrimonio**). In fondo ci sono le **Impostazioni**, il tema chiaro/scuro e il menu «⋯» con le altre azioni. Con la finestra stretta restano solo le icone.

### Registro

Qui si inseriscono e si consultano i Movimenti.

- **Nuovo Movimento**: data, Tipo (Entrata o Uscita), Categoria del Tipo scelto, importo in euro sempre positivo, descrizione e Conto facoltativi. Un rimborso è un'Entrata, non un'Uscita negativa.
- **Filtri**: anno, mese, Tipo, Categoria e Conto. Il filtro sta nell'URL.
- **Modifica**: «Modifica» sulla riga apre la riga intera; il doppio clic su una cella modifica solo quel campo (Invio o uscita dal campo salva, Esc annulla).
- **Duplica**: crea una copia identica da ritoccare.
- **Elimina**: chiede conferma sulla riga. Non si può annullare.

### Riepilogo annuale

Per l'anno scelto mostra mese per mese i totali di Entrate e Uscite, divisi per Categoria, e i totali dell'anno divisi per Conto (i Movimenti senza Conto a parte). Il tab Registro aperto da qui mostra lo stesso anno.

### Patrimonio

Registra quanto vale, alla fine di ogni mese, ciò che possiedi (Attività) e ciò che devi (Passività). È separato dai Movimenti.

1. Aggiungi le Voci patrimoniali (es. «Conto Fineco», «ETF World», «Mutuo casa»), ognuna in una Categoria patrimoniale.
2. Inserisci i Valori nelle celle della tabella, sempre positivi anche per le Passività. Una cella vuota non vale zero: zero è un Valore vero.
3. A inizio mese usa «Copia dal mese precedente» per riempire le celle vuote con i Valori del mese prima (nella Vista Trimestre: «Copia dal trimestre precedente»). Non sovrascrive e salta le Voci chiuse.

La **Vista** Mese / Trimestre cambia solo la lettura: nel Trimestre ogni colonna mostra il Valore dell'ultimo mese del trimestre. I totali in alto (Attività, Passività, Patrimonio netto) riassumono l'ultimo periodo con almeno un Valore. Il netto è *parziale* se manca il Valore di una Voce che in quel periodo esiste.

Una Voce che non esiste più (mutuo estinto, auto venduta) si **chiude**: resta negli anni in cui ha Valori e sparisce dagli altri. Si elimina solo una Voce senza Valori.

### Impostazioni

Si aprono dalla barra laterale o con ⌘, / Ctrl+,. Tre tab: **Categorie**, **Conti** e **Categorie patrimoniali**.

- **Aggiungere e rinominare** Categorie, Conti e Categorie patrimoniali.
- **Archiviare**: ritira dall'uso per i nuovi inserimenti, ma lascia intatti i dati esistenti. **Riattivare** la riporta in uso.
- **Riassegnare**: sposta tutti i Movimenti di una Categoria o di un Conto verso un altro, ad esempio per svuotarli ed eliminarli.
- **Eliminare**: possibile solo senza Movimenti (Categorie e Conti) o senza Voci (Categorie patrimoniali).

### Backup

Dal menu «⋯» o dal menu nativo **File**:

- **Esporta backup…** salva una copia di tutti i dati (Movimenti, Categorie, Conti, Patrimonio) in un file a tua scelta.
- **Importa backup…** **sostituisce** tutti i dati attuali con quelli del file, senza unirli. Subito dopo, «Annulla» sul toast ripristina i dati di prima.

Un Backup di una versione precedente dell'app si importa e si aggiorna da solo.

## Sviluppo

- Architettura e come aggiungere operazioni, pagine o componenti: `docs/architettura.md`.
- Regole di codice per le review: `CODING_STANDARDS.md`.
- Decisioni: `docs/adr/`.

Prima di proporre una modifica:

```sh
pnpm check
```

Esegue lint, build del frontend, `cargo fmt --check`, `clippy`, i test Rust e verifica che i binding TypeScript in `src/bindings/` siano aggiornati (si rigenerano con `pnpm bindings`). La CI esegue lo stesso comando.
