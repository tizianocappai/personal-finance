# AGENTS.md

## Codebase

- Aggiungere un'operazione, una pagina o un componente shadcn: `docs/architettura.md` (passi comuni e indice dei file per area).
- Prima di dichiarare finito un lavoro: `pnpm fix` (cargo fmt + eslint --fix; non c'è Prettier), poi `pnpm check` (lint, build, fmt, clippy, test, binding aggiornati e tracciati da git).
- Review: `CODING_STANDARDS.md`.

## Agent skills

### Issue tracker

Issues are tracked in GitHub Issues (tizianocappai/personal-finance) via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default canonical labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
