# Finanze

App desktop per tenere da soli i conti personali: registri Entrate e Uscite, leggi il Riepilogo annuale e segui il Patrimonio mese per mese. I dati restano in un file SQLite sul tuo computer: niente account, niente cloud, funziona offline.

Stato: versione 0.1, progetto personale in sviluppo attivo. Oggi solo in italiano e solo in euro. Installer pronto per macOS; su Windows e Linux si compila dal sorgente.

## Per chi è

Per chi fa i conti una volta al mese: a inizio o fine mese inserisce i Movimenti a blocchi, aggiorna i Valori del Patrimonio e guarda dove sono andati i soldi.

Cosa la distingue da un foglio di calcolo:

- **Regole precise.** Ogni Categoria appartiene a un solo Tipo, gli importi sono sempre positivi (un rimborso è un'Entrata) e nel Patrimonio una cella vuota non vale zero.
- **Patrimonio separato dai Movimenti.** Il Patrimonio fotografa ogni mese ciò che possiedi e ciò che devi; i Movimenti registrano il denaro che passa.
- **I dati sono tuoi.** Nessuna funzione usa la rete. Il Backup è una copia del file, da tenere dove vuoi.

Cosa non fa: niente budget, obiettivi o consigli, niente sincronizzazione tra dispositivi, niente collegamento alla banca. Un Conto non ha saldo. Se ti servono queste cose, usa un'altra app.

## Installare su macOS

Apri il Terminale e incolla:

```sh
curl -fsSL https://github.com/tizianocappai/personal-finance/releases/latest/download/install.sh | sh
```

Lo script ([`install.sh`](install.sh)) scarica l'ultima versione dalla pagina [Releases](https://github.com/tizianocappai/personal-finance/releases) e ne verifica lo SHA-256. Poi installa `Finanze.app` in `/Applications` (o in `~/Applications` se non hai i permessi) e la apre. Non chiede la password e non usa `sudo`. Funziona su Mac Apple Silicon e Intel.

### In alternativa: la DMG

1. Scarica `Finanze-macos.dmg` dall'[ultima Release](https://github.com/tizianocappai/personal-finance/releases/latest).
2. Aprila e trascina Finanze in Applicazioni.
3. Al primo avvio macOS blocca l'app, perché non è notarizzata da Apple. Vai in **Impostazioni di Sistema → Privacy e sicurezza** e scegli **Apri comunque**. Serve solo la prima volta.

Con lo script questo passaggio non serve: macOS mette in quarantena solo i file scaricati dal browser, non quelli scaricati con `curl`.

### Prima di fidarti dello script

Il controllo SHA-256 garantisce che il file non si è rovinato durante il download. Non garantisce chi l'ha pubblicato: l'hash arriva dalla stessa Release. Se vuoi controllare prima di eseguire, leggi [`install.sh`](install.sh) (sono circa 50 righe).

## Aggiornare

Chiudi Finanze e rilancia lo stesso comando:

```sh
curl -fsSL https://github.com/tizianocappai/personal-finance/releases/latest/download/install.sh | sh
```

Lo script sostituisce l'app con l'ultima versione. I dati non si toccano: stanno in un'altra cartella (sotto) e la nuova versione li aggiorna da sola al primo avvio. Per sicurezza, prima di aggiornare fai un Backup dal menu **File → Esporta backup…**.

Se hai installato con la DMG, scarica la nuova DMG e sostituisci l'app in Applicazioni.

Le novità di ogni versione sono nella pagina [Releases](https://github.com/tizianocappai/personal-finance/releases). L'app non controlla da sola se ci sono aggiornamenti.

## Dove stanno i dati

Il database è il file `finanze.sqlite` nella cartella dati dell'app:

- macOS: `~/Library/Application Support/it.tizianocappai.finanze/`
- Windows: `%APPDATA%\it.tizianocappai.finanze\`
- Linux: `~/.local/share/it.tizianocappai.finanze/`

Si crea al primo avvio, con le Categorie e le Categorie patrimoniali predefinite. Disinstallare l'app non lo cancella. Per conservarlo o spostarlo su un altro computer usa il Backup.

## Usare l'app

La guida alle pagine (Registro, Riepilogo annuale, Patrimonio, Impostazioni, Backup) è in [`docs/uso.md`](docs/uso.md). I termini usati nell'app sono definiti in [`GLOSSARY.md`](GLOSSARY.md).

## Compilare dal sorgente

Serve su Windows e Linux, o per lavorare al codice.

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

Poi:

```sh
git clone https://github.com/tizianocappai/personal-finance.git
cd personal-finance
corepack enable
pnpm install
pnpm tauri build
```

Il pacchetto per il sistema operativo corrente (`.app`/`.dmg` su macOS, `.msi`/`.exe` su Windows, `.deb`/`.AppImage`/`.rpm` su Linux) finisce in `target/release/bundle/`.

## Sviluppo

```sh
pnpm tauri dev
```

Avvia Vite su `http://localhost:1420` e apre la finestra dell'app con il ricaricamento automatico. Il primo avvio compila le dipendenze Rust e richiede qualche minuto.

- Stack: Tauri v2, React + TypeScript, dominio in Rust con SQLite (`docs/adr/0002-stack-tauri-react-rusqlite.md`).
- Architettura e come aggiungere operazioni, pagine o componenti: `docs/architettura.md`.
- Regole di codice per le review: `CODING_STANDARDS.md`.
- Decisioni: `docs/adr/`.

Prima di proporre una modifica:

```sh
pnpm check
```

Esegue lint, build del frontend, `cargo fmt --check`, `clippy`, i test Rust e verifica che i binding TypeScript in `src/bindings/` siano aggiornati (si rigenerano con `pnpm bindings`). La CI esegue lo stesso comando.

### Pubblicare una versione

1. Aggiorna `version` in `src-tauri/tauri.conf.json` (es. `0.2.0`).
2. Fai commit e crea il tag con lo stesso numero: `git tag v0.2.0 && git push origin main v0.2.0`.

Il workflow `.github/workflows/release.yml` compila l'app universal per macOS e pubblica la Release con `Finanze-macos.app.tar.gz`, `Finanze-macos.dmg`, `install.sh` e `SHA256SUMS`. Se il tag non corrisponde alla versione, si ferma.

## Licenza

[MIT](LICENSE).
