# Pubblicare una nuova versione

Il workflow `.github/workflows/release.yml` parte dai tag `v*`. Compila l'app universal per macOS e pubblica la Release con `Finanze-macos.app.tar.gz`, `Finanze-macos.dmg`, `install.sh` e `SHA256SUMS`.

1. Controlla che `main` sia pulito e aggiornato: `git status` e `git pull`.
2. Lancia `pnpm check`: deve passare tutto.
3. Scegli il nuovo numero di versione: patch (`0.1.1`) per le correzioni, minor (`0.2.0`) per le funzioni nuove.
4. Aggiorna `version` in `src-tauri/tauri.conf.json` con quel numero.
5. Fai il commit: `git commit -am "Porta la versione a 0.2.0"`.
6. Crea il tag con lo stesso numero preceduto da `v`: `git tag v0.2.0`.
7. Fai il push del commit e del tag: `git push origin main v0.2.0`.
8. Segui il workflow con `gh run watch`, oppure dalla scheda Actions su GitHub. Se si ferma subito, il tag non corrisponde alla versione.
9. Se fallisce la creazione della DMG ("Resource busy"), rilancia il job da Actions.
10. A Release pubblicata, aggiorna l'app con il comando `curl` del README e controlla le note generate in Releases.
