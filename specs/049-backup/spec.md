# Spec 049: Backup and restore

> **Objective:** never lose months of progress because of the database.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

## Current behaviour
- `tools/backup.py dump --server <name or url> --out <folder>` saves every table to one compressed file that only the computer's owner can read. It refuses a folder inside a git repository, because the file holds private player data.
- `tools/backup.py check <file>` lists what a file holds.
- `tools/backup.py restore <file> --server <name or url> [--only a,b] [--skip a,b]` inserts what is missing and updates by primary key what exists. It never deletes, and it leaves out the schedules and the live connections (`viewer`).
- A file taken before a schema change still restores: rows of tables that no longer exist are skipped, and columns that no longer exist are dropped from each row; both are listed under "Avisos" at the end. A table that gained columns is filled by SQL only where it can.
- Some rows can only be written by the module. For them, publish a build made with `--features restore` while nobody plays, restore, and publish the normal build right after. The normal build has none of these commands.
- Backups are manual, and made only when the project owner asks. Nothing runs them by itself, on purpose, not even before an update.

## Acceptance criteria
- [x] Full dump and restore into an empty local database gave identical tables
- [x] Copies are made only on request
- [x] A dump of the old schema restored into the 2026-12-26 schema (local test server, `tools/backup_test.py`)

## Dúvidas

**D1. Onde e com que frequência guardar as cópias?**
- a) (recomendado) Todo dia, em outra máquina, mantendo 14 dias.
- b) À mão, antes de cada atualização do servidor.

**Resposta:** Manual, e só quando o dono do projeto pedir. _(2026-12-24)_

**D2. A cópia deve ser protegida por senha?**
Hoje o arquivo fica comprimido mas legível por quem o abrir, e guarda dados privados dos jogadores e das contas Steam. Uma senha protege a cópia se o computador ou o disco forem perdidos, mas sem a senha a cópia não serve para nada.
- a) (recomendado) Sim: o `dump` pede uma senha e o `restore` pede a mesma; a senha fica num gerenciador de senhas.
- b) Não: o cuidado fica com o disco do computador, que já pode ser cifrado pelo sistema.

**Resposta:**
