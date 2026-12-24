# Spec 049: Backup and restore

> **Objective:** never lose months of progress because of the database.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour
- `tools/backup.py dump --server <name or url> --out <folder>` saves every table except schedules and live connections to one compressed file. It refuses a folder inside a git repository, because the file holds private player data.
- `tools/backup.py check <file>` lists what a file holds.
- `tools/backup.py restore <file> --server <name or url> [--only a,b]` inserts what is missing and updates by primary key what exists. It never deletes.
- Some rows can only be written by the module. For them, publish a build made with `--features restore` while nobody plays, restore, and publish the normal build right after. The normal build has none of these commands.
- Nothing runs the backup by itself yet.

## Acceptance criteria
- [x] Full dump and restore into an empty local database gave identical tables
- [ ] A scheduled copy of the real database

## Dúvidas

**D1. Onde e com que frequência guardar as cópias?**
- a) (recomendado) Todo dia, em outra máquina, mantendo 14 dias.
- b) À mão, antes de cada atualização do servidor.

**Resposta:** _(aguardando)_
