# Installer da Terminale in una riga

Domanda: Finanze (Tauri 2) può avere un installer da Terminale come quello di Freefall?

```sh
curl -fsSL https://walidboulanouar.github.io/freefall/install.sh | sh
```

Ricerca del 2026-12-17. Fonti primarie citate per ogni affermazione; le verifiche fatte a mano su questa macchina (macOS 26.7.3, curl 8.7.1) sono segnate come «verificato in locale».

> **Aggiornamento 2026-12-17**: il repository ora è pubblico. L'installer è implementato in `install.sh` e `.github/workflows/release.yml`, con un unico binario `universal-apple-darwin` al posto delle due architetture e la firma ad-hoc in `tauri.conf.json`. Le bozze qui sotto restano come traccia della ricerca.

## Verdetto

Fattibile dal punto di vista tecnico, ed è a costo zero se si accetta un'app con firma ad-hoc non notarizzata: un file scaricato con `curl` non riceve `com.apple.quarantine`, quindi Gatekeeper non blocca il primo avvio. **Blocco principale**: il repository è `PRIVATE`. Asset delle Release, `raw.githubusercontent.com` e GitHub Pages non sono raggiungibili senza autenticazione, quindi un `curl | sh` anonimo oggi non funziona. Serve rendere pubblico il repo, oppure un repo pubblico separato solo per le release, oppure un hosting diverso. Al momento non esistono né un workflow di release né Release o tag.

## Stato attuale del repo

- `src-tauri/tauri.conf.json`: `productName` «Finanze», `version` 0.1.0, `identifier` `it.tizianocappai.finanze`, `bundle.targets: "all"`. Non ci sono una sezione `bundle.macOS`, un `signingIdentity` né il plugin updater (`createUpdaterArtifacts` assente).
- `.github/workflows/`: c'è solo `check.yml` (lint, build e test su `ubuntu-latest` con pnpm e Node 24). Nessun workflow di release.
- `gh repo view --json visibility` restituisce `PRIVATE`. Non esistono tag né Release.
- Verificato in locale: senza autenticazione, `https://github.com/tizianocappai/personal-finance/releases/latest/download/x` e `https://raw.githubusercontent.com/tizianocappai/personal-finance/main/README.md` restituiscono entrambi 404.

## 1. Fattibilità e cosa fa install.sh

### Il modello Freefall

Lo script di Freefall è stato letto come dato non fidato e non è stato eseguito (https://walidboulanouar.github.io/freefall/install.sh). Ecco cosa fa:

- Scarica da `https://github.com/$REPO/releases/latest/download`, cioè l'URL stabile dell'ultima Release documentato da GitHub (`/releases/latest/download/asset-name.zip`, https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases).
- Usa `curl -fsSL --proto '=https,file' --proto-redir '=https' --retry 2`. `-f` fa fallire curl sugli errori HTTP invece di salvare la pagina d'errore. `--proto` e `--proto-redir` limitano i protocolli ammessi, anche sui redirect (https://curl.se/docs/manpage.html; `man curl`).
- Scarica `SHA256SUMS` dalla stessa Release e confronta l'hash del file con `sha256sum` oppure con `shasum -a 256` (`man shasum`: `-a 256`, `-c/--check`). Se l'hash manca o non coincide, esce prima di installare.
- Su macOS controlla la versione con `sw_vers` e scarica una DMG, che monta con `hdiutil attach -nobrowse -readonly`. Copia l'app con `ditto` in una cartella di staging, poi la sposta in `/Applications` se è scrivibile, altrimenti in `~/Applications`. Non usa mai `sudo`.
- Esegue `xattr -dr com.apple.quarantine` sull'app installata e poi la apre. Non fa alcun controllo `codesign` o `spctl`.
- Su Linux installa un AppImage in `~/.local/bin`. Su Windows stampa l'URL dell'MSI ed esce.

### Cosa farebbe la versione per Finanze

È più semplice usare un `.app.tar.gz` invece della DMG, perché evita `hdiutil` e il montaggio:

1. Controlla che il sistema sia macOS (`uname -s`) e rileva l'architettura (`uname -m`: `arm64` o `x86_64`).
2. Scarica `SHA256SUMS` e `Finanze-macos-<arch>.app.tar.gz` da `releases/latest/download`.
3. Verifica lo SHA-256 e, se non coincide, esce senza toccare nulla.
4. Estrae l'archivio in una cartella temporanea e sostituisce `~/Applications/Finanze.app` con un `mv`. Non serve `sudo`, perché `~/Applications` appartiene all'utente.
5. Toglie la quarantena: con curl non serve (vedi §2), ma è un'operazione innocua e utile come difesa. Infine apre l'app con `open`.

## 2. Gatekeeper

- **Quarantena con curl.** L'attributo `com.apple.quarantine` lo applica l'app che scrive il file, se lo chiede: `LSFileQuarantineEnabled` è descritto come «whether the files this app creates are quarantined by default» (https://developer.apple.com/documentation/bundleresources/information-property-list/lsfilequarantineenabled). curl scrive xattr solo con `--xattr`, e anche in quel caso solo `xdg.origin.url` e `mime_type` (`man curl`). Verificato in locale: un file scaricato con `curl -fsSL -o` ha solo `com.apple.provenance` e nessun `com.apple.quarantine`. `com.apple.provenance` è un attributo diverso, che Apple non documenta pubblicamente. Di conseguenza il flusso `curl | sh` aggira il controllo di Gatekeeper al primo avvio, perché Gatekeeper «requests user approval before opening downloaded software for the first time» (https://support.apple.com/guide/security/gatekeeper-and-runtime-protection-sec5599b66df/web), e quel «downloaded» passa dalla quarantena. È proprio questo il motivo per cui l'approccio funziona con app non notarizzate, ed è anche il suo rischio (§4).
- **Firma.** Su Apple Silicon «code-signing is required for all apps from the Internet» (https://v2.tauri.app/distribute/sign/macos/). La firma ad-hoc si ottiene con `"signingIdentity": "-"`, senza account Apple. Tauri avverte però che la firma ad-hoc non evita all'utente l'approvazione in Privacy & Security (stessa pagina), ma questo vale per i file in quarantena, cioè per la DMG scaricata dal browser.
- **Notarizzazione.** Richiede un certificato Developer ID, quindi l'Apple Developer Program a pagamento: «paid (99$ per year)». Con un account gratuito «you will not be able to notarize your application and it will still show up as not verified» (https://v2.tauri.app/distribute/sign/macos/). In CI le variabili sono `APPLE_ID`, `APPLE_PASSWORD` e `APPLE_TEAM_ID`, oppure `APPLE_API_ISSUER`, `APPLE_API_KEY` e `APPLE_API_KEY_PATH` (stessa pagina).
- **App non notarizzata scaricata dal browser (Sequoia/Tahoe).** Da macOS Sequoia «users will no longer be able to Control-click to override Gatekeeper […] They'll need to visit System Settings > Privacy & Security» (https://developer.apple.com/news/?id=saqachfa). La procedura attuale: si prova ad aprire l'app, poi Impostazioni di Sistema → Privacy e sicurezza → «Apri comunque», poi conferma; da lì in poi l'app resta un'eccezione (https://support.apple.com/en-us/102445). Per la DMG diretta questo è il percorso obbligato finché l'app non è notarizzata.

## 3. Pipeline necessaria

- **Build.** Il workflow ufficiale di Tauri v2 usa `tauri-apps/tauri-action@v1` con una matrice `macos-latest` × `--target aarch64-apple-darwin` / `--target x86_64-apple-darwin` e `permissions: contents: write`. Crea una Release in bozza con `tagName: app-v__VERSION__` (https://v2.tauri.app/distribute/pipelines/github/, https://github.com/tauri-apps/tauri-action). L'esempio ufficiale usa npm, quindi va adattato a pnpm come in `check.yml`.
- **Artefatti.** `tauri build --bundles dmg` produce la DMG (https://v2.tauri.app/distribute/dmg/). Il `.app.tar.gz` lo genera Tauri solo con `createUpdaterArtifacts`, insieme al file `.sig` (https://v2.tauri.app/plugin/updater/). Senza updater conviene creare il tar a mano dal `.app`. I nomi degli asset generati da tauri-action includono versione e architettura, quindi per URL stabili (`releases/latest/download/<nome>`) conviene caricare copie con nome fisso e un `SHA256SUMS` con `gh release upload`.
- **Limiti delle Release.** Ogni file deve stare sotto 2 GiB e non ci sono limiti di banda (https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases).
- **Hosting di install.sh.** Le opzioni sono un asset della Release (`releases/latest/download/install.sh`), `raw.githubusercontent.com` o GitHub Pages. Pages su un repo privato non è un'opzione: il piano Free offre «GitHub Pages in public repositories» e, per i privati, la documentazione rimanda a Pro e organizzazioni (https://docs.github.com/en/get-started/learning-about-github/githubs-plans).
- **Repo privato: blocco.** «Private repositories are only accessible to you, people you explicitly share access with» (https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories). Verificato in locale: gli URL anonimi restituiscono 404. Le soluzioni possibili:
  - rendere pubblico `personal-finance`;
  - creare un repo pubblico solo per le release (per esempio `finanze-releases`) in cui il workflow del repo privato pubblica gli asset, con un token che ha permesso di scrittura sul repo pubblico;
  - usare un hosting statico esterno.

## 4. Sicurezza di `curl | sh` e dello SHA-256

- `curl | sh` esegue codice remoto con i permessi dell'utente. Chi controlla l'URL, o lo compromette, controlla la macchina. Il `-f` di curl evita di eseguire una pagina d'errore HTTP, ma non protegge da un download troncato: la mitigazione standard è racchiudere tutto lo script in una funzione `main` chiamata sull'ultima riga, come fa Freefall.
- Lo SHA-256 letto da `SHA256SUMS` nella stessa Release **protegge** da download corrotti o troncati, e da un asset sostituito senza aggiornare `SHA256SUMS`.
- **Non protegge** da chi può scrivere sulla Release o sul repo, perché può cambiare sia l'asset sia `SHA256SUMS`, e anche `install.sh`. Il checksum viene dalla stessa origine, quindi garantisce l'integrità ma non l'autenticità. Freefall dichiara «checks the SHA-256 before it installs anything», ed è vero, ma la fiducia resta tutta in GitHub e nell'account del maintainer.
- Togliere la quarantena, o non averla affatto perché si usa curl, elimina anche il controllo di notarizzazione e malware di Gatekeeper al primo avvio (https://support.apple.com/guide/security/gatekeeper-and-runtime-protection-sec5599b66df/web). Per un'app personale firmata ad-hoc è un compromesso accettabile, ma va dichiarato.
- Per avere autenticità servirebbe una firma su `SHA256SUMS` con una chiave che non sta su GitHub (minisign, GPG), oppure la notarizzazione Apple, che lo script può verificare con `spctl`/`codesign`. Il plugin updater di Tauri firma già gli artefatti e il controllo della firma «cannot be disabled» (https://v2.tauri.app/plugin/updater/).

## 5. Alternative

| Opzione | Costo | Esperienza utente | Note |
|---|---|---|---|
| DMG diretta dalla Release | 0 € | Senza notarizzazione: «Apri comunque» in Privacy e sicurezza (https://support.apple.com/en-us/102445) | La più semplice da produrre (`--bundles dmg`) |
| `curl \| sh` | 0 € | Una riga, nessun avviso Gatekeeper | Richiede asset pubblici |
| Homebrew cask (tap personale) | 0 € | `brew install --cask` | Il tap è un repo pubblico `homebrew-<nome>`, da aggiornare a ogni release. Non verificato su fonti primarie in questa ricerca |
| Notarizzazione + DMG | 99 $/anno | Apertura senza avvisi | Variabili `APPLE_*` in CI (https://v2.tauri.app/distribute/sign/macos/) |
| Tauri updater plugin | 0 € (chiave propria) | Aggiornamenti in-app dopo la prima installazione | `latest.json` su `releases/latest/download` generato da tauri-action (https://v2.tauri.app/plugin/updater/). Si affianca all'installer, non lo sostituisce |

Linux: AppImage in `~/.local/bin`, come fa Freefall (`check.yml` installa già le dipendenze WebKit). Windows: niente `sh`, quindi si linka l'MSI o l'NSIS prodotto da `tauri build`.

## 6. Passi consigliati per questo repo

1. **Decidere dove vivono gli asset pubblici**: repo pubblico, repo pubblico separato per le release, o nessun installer anonimo. Senza questa decisione gli altri passi non servono a niente.
2. Aggiungere a `tauri.conf.json` `bundle.macOS.signingIdentity: "-"`, per una firma ad-hoc coerente dell'intero bundle (https://v2.tauri.app/distribute/sign/macos/).
3. Creare un workflow `release.yml` attivato dai tag `v*`, su `macos-latest`, con i target arm64 e x86_64. Il workflow carica asset con nome fisso, `SHA256SUMS` e `install.sh`.
4. Scrivere `install.sh` nel repo (e caricarlo come asset), con `set -eu`, tutto dentro `main` e nessun `sudo`.
5. Aggiungere al README le due strade: la riga `curl` e la DMG con l'istruzione «Apri comunque».
6. In seguito: plugin updater (riusa `latest.json` e la firma degli artefatti) ed eventualmente la notarizzazione.

### Bozza di install.sh

```sh
#!/bin/sh
# Installer di Finanze: scarica dall'ultima Release, verifica SHA-256, installa in ~/Applications.
set -eu

REPO="tizianocappai/personal-finance"   # deve essere pubblico (vedi §3)
BASE="https://github.com/$REPO/releases/latest/download"
DEST="${FINANZE_INSTALL_DIR:-$HOME/Applications}"

fetch() { curl -fsSL --proto '=https' --proto-redir '=https' --retry 2 -o "$2" "$1"; }

main() {
  [ "$(uname -s)" = Darwin ] || { echo "Solo macOS: scarica il pacchetto dalla pagina Releases." >&2; exit 1; }
  case "$(uname -m)" in
    arm64) arch=aarch64 ;;
    x86_64) arch=x86_64 ;;
    *) echo "Architettura non supportata" >&2; exit 1 ;;
  esac
  asset="Finanze-macos-$arch.app.tar.gz"

  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT INT TERM

  fetch "$BASE/SHA256SUMS" "$tmp/SHA256SUMS"
  fetch "$BASE/$asset" "$tmp/$asset"

  expected=$(awk -v f="$asset" '$2 == f || $2 == "*"f { print $1 }' "$tmp/SHA256SUMS")
  actual=$(shasum -a 256 "$tmp/$asset" | awk '{ print $1 }')
  [ -n "$expected" ] && [ "$expected" = "$actual" ] || { echo "SHA-256 non corrisponde: niente installato." >&2; exit 1; }

  tar -xzf "$tmp/$asset" -C "$tmp"
  mkdir -p "$DEST"
  rm -rf "$DEST/Finanze.app"
  mv "$tmp/Finanze.app" "$DEST/Finanze.app"
  xattr -dr com.apple.quarantine "$DEST/Finanze.app" 2>/dev/null || true  # difensivo: curl non la imposta
  echo "Installato in $DEST/Finanze.app"
  [ "${FINANZE_NO_OPEN:-0}" = 1 ] || open "$DEST/Finanze.app"
}

main "$@"   # ultima riga: un download troncato non esegue nulla a metà
```

### Bozza del workflow di release

Senza tauri-action, per avere nomi degli asset stabili. tauri-action resta un'alternativa valida (§3).

```yaml
name: release
on:
  push:
    tags: ['v*']

permissions:
  contents: write

jobs:
  build-macos:
    strategy:
      matrix:
        target: [aarch64-apple-darwin, x86_64-apple-darwin]
    runs-on: macos-latest
    steps:
      - uses: actions/checkout@v4
      - uses: Swatinem/rust-cache@v2
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with: { node-version: 24, cache: pnpm }
      - run: rustup target add ${{ matrix.target }}   # rust-toolchain.toml fissa la versione
      - run: pnpm install --frozen-lockfile
      - run: pnpm tauri build --target ${{ matrix.target }} --bundles app,dmg
      - name: Impacchetta con nomi stabili
        run: |
          arch=${{ matrix.target }}; arch=${arch%%-*}
          b=target/${{ matrix.target }}/release/bundle
          mkdir out
          tar -czf out/Finanze-macos-$arch.app.tar.gz -C $b/macos Finanze.app
          cp $b/dmg/*.dmg out/Finanze-macos-$arch.dmg
      - uses: actions/upload-artifact@v4
        with: { name: mac-${{ matrix.target }}, path: out/* }

  publish:
    needs: build-macos
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/download-artifact@v4
        with: { path: out, merge-multiple: true }
      - run: cp install.sh out/ && (cd out && sha256sum Finanze-* > SHA256SUMS)
      - run: gh release create "$GITHUB_REF_NAME" out/* --title "Finanze $GITHUB_REF_NAME" --generate-notes
        env: { GH_TOKEN: '${{ secrets.GITHUB_TOKEN }}' }
        # Con repo pubblico separato: --repo tizianocappai/finanze-releases e un token con scrittura su quel repo.
```

Da verificare quando si implementa:

- il percorso di output `target/<target>/release/bundle/...`, che dipende dal workspace Cargo alla radice;
- che `--target` funzioni con il `rust-toolchain.toml` fissato;
- che `install.sh` e il formato di `SHA256SUMS` combacino (`sha256sum` su Linux scrive `<hash>  <file>`).
