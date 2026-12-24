# Spec 049: Backup and restore

> **Objective:** never lose months of progress because of the database.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour
- `tools/backup.py dump --server <name or url> --out <folder>` saves every table except schedules and live connections to one compressed file. It refuses a folder inside a git repository, because the file holds private player data.
- `tools/backup.py check <file>` lists what a file holds.
- `tools/backup.py restore <file> --server <name or url> [--only a,b]` inserts what is missing and updates by primary key what exists. It never deletes.
- Some rows can only be written by the module. For them, publish a build made with `--features restore` while nobody plays, restore, and publish the normal build right after. The normal build has none of these commands.
- Backups are manual, and made only when the project owner asks. Nothing runs them by itself, on purpose, not even before an update.

## Acceptance criteria
- [x] Full dump and restore into an empty local database gave identical tables
- [x] Copies are made only on request

## Dúvidas

**D1. Onde e com que frequência guardar as cópias?**
- a) (recomendado) Todo dia, em outra máquina, mantendo 14 dias.
- b) À mão, antes de cada atualização do servidor.

**Resposta:** Manual, e só quando o dono do projeto pedir. _(2026-12-24)_
