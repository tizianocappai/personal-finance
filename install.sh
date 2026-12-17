#!/bin/sh
# Installa o aggiorna Finanze su macOS dall'ultima Release su GitHub.
# Verifica lo SHA-256 prima di toccare qualcosa e non usa sudo.
# Uso: curl -fsSL https://github.com/tizianocappai/personal-finance/releases/latest/download/install.sh | sh
set -eu

REPO="tizianocappai/personal-finance"
BASE="https://github.com/$REPO/releases/latest/download"
ASSET="Finanze-macos.app.tar.gz"

fail() {
  echo "Errore: $1" >&2
  exit 1
}

fetch() {
  curl -fsSL --proto '=https' --proto-redir '=https' --retry 2 -o "$2" "$1"
}

main() {
  [ "$(uname -s)" = Darwin ] || fail "l'installer funziona solo su macOS. Su Windows e Linux compila dal sorgente (vedi il README)."

  # /Applications è scrivibile senza sudo per gli utenti amministratori; altrimenti ~/Applications.
  if [ -w /Applications ]; then dest=/Applications; else dest="$HOME/Applications"; fi

  if pgrep -f "Finanze.app/Contents/MacOS/" >/dev/null 2>&1; then
    fail "Finanze è aperta. Chiudila e rilancia il comando."
  fi

  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT INT TERM

  echo "Scarico l'ultima versione di Finanze…"
  fetch "$BASE/SHA256SUMS" "$tmp/SHA256SUMS"
  fetch "$BASE/$ASSET" "$tmp/$ASSET"

  expected=$(awk -v f="$ASSET" '$2 == f || $2 == "*" f { print $1 }' "$tmp/SHA256SUMS")
  actual=$(shasum -a 256 "$tmp/$ASSET" | awk '{ print $1 }')
  [ -n "$expected" ] && [ "$expected" = "$actual" ] || fail "lo SHA-256 non corrisponde. Non ho installato niente."

  tar -xzf "$tmp/$ASSET" -C "$tmp"
  mkdir -p "$dest"
  rm -rf "$dest/Finanze.app"
  mv "$tmp/Finanze.app" "$dest/Finanze.app"

  echo "Finanze installata in $dest/Finanze.app"
  open "$dest/Finanze.app"
}

# Ultima riga: se il download dello script si interrompe, non viene eseguito niente a metà.
main "$@"
