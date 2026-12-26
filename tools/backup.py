#!/usr/bin/env python3
import argparse
import gzip
import json
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HELP = """Backup e restauração do banco do jogo.

  tools/backup.py dump    --server <nome ou url> --out <pasta fora do repositório>
  tools/backup.py check   <arquivo.json.gz>
  tools/backup.py restore <arquivo.json.gz> --server <nome ou url> [--only tabela,tabela] [--skip tabela,tabela]

O backup guarda dados privados dos jogadores: nunca coloque dentro do repositório.
A restauração insere o que falta e atualiza, pela chave primária, o que já existe.
Para jogadores, missões e talentos voltarem, publique antes o servidor compilado com
`--features restore`, sem ninguém jogando, e publique o servidor normal logo depois.
"""
FLAT = {"String", "Bool", "U8", "U16", "U32", "U64", "I8", "I16", "I32", "I64", "F32", "F64"}
SKIP = ("scheduled_", "viewer")
BATCH = 100
WORKERS = 6


def spacetime(args, *rest):
    cmd = ["spacetime"]
    if args.config:
        cmd += ["--config-path", args.config]
    out = subprocess.run(cmd + list(rest), capture_output=True, text=True)
    if out.returncode != 0:
        raise RuntimeError(out.stderr.strip()[-400:])
    return out.stdout


def sql(args, query):
    text = spacetime(args, "sql", "-s", args.server, "--format", "json", args.database, query)
    return json.loads(text[text.index("["):])[0]


def tables(args):
    text = spacetime(args, "describe", "-s", args.server, "--json", args.database)
    sections = json.loads(text[text.index("{"):])["sections"]
    found = next(s["Tables"] for s in sections if "Tables" in s)
    return {t["source_name"]: t["primary_key"] for t in found}


def kind_of(column):
    return next(iter(column["algebraic_type"]))


def dump(args):
    out = Path(args.out).expanduser().resolve()
    if any((p / ".git").exists() for p in [out, *out.parents]):
        sys.exit("Escolha uma pasta fora do repositório: o backup tem dados privados.")
    out.mkdir(parents=True, exist_ok=True)
    data = {"database": args.database, "taken_at": int(time.time()), "tables": {}}
    for name, key in sorted(tables(args).items()):
        got = sql(args, f"SELECT * FROM {name}")
        columns = [[c["name"]["some"], kind_of(c)] for c in got["schema"]["elements"]]
        data["tables"][name] = {"key": key, "columns": columns, "rows": got["rows"]}
    path = out / f"{args.database}-{time.strftime('%Y%m%d-%H%M%S')}.json.gz"
    part = path.with_suffix(".part")
    with gzip.open(part, "wt", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False)
    part.chmod(0o600)
    part.rename(path)
    summary(load(path))
    print(path)


def load(path):
    with gzip.open(path, "rt", encoding="utf-8") as f:
        data = json.load(f)
    for name, t in data["tables"].items():
        for row in t["rows"]:
            if len(row) != len(t["columns"]):
                sys.exit(f"Backup estragado: linha incompleta em {name}")
    return data


def summary(data):
    full = {n: len(t["rows"]) for n, t in data["tables"].items() if t["rows"]}
    print(f"{len(data['tables'])} tabelas, {sum(full.values())} linhas, {len(full)} tabelas com dados")


def literal(value, kind):
    if kind == "String":
        return "'" + value.replace("'", "''") + "'"
    if kind == "Bool":
        return "true" if value else "false"
    return repr(value)


def reducers(args):
    text = spacetime(args, "describe", "-s", args.server, "--json", args.database)
    sections = json.loads(text[text.index("{"):])["sections"]
    return {r["source_name"] for s in sections if "Reducers" in s for r in s["Reducers"]}


def shape(args, name):
    got = sql(args, f"SELECT * FROM {name}")
    return [c["name"]["some"] for c in got["schema"]["elements"]], got["rows"]


def fit(t, current):
    names = [c for c, _ in t["columns"]]
    gone = [c for c in names if c not in current]
    if not gone or any(c not in names for c in current):
        return t, []
    keep = [names.index(c) for c in current]
    key = [keep.index(k) for k in t["key"] if k in keep]
    rows = [[r[i] for i in keep] for r in t["rows"]]
    return {"key": key, "columns": [t["columns"][i] for i in keep], "rows": rows}, gone


def through_module(args, name, t, current):
    if [c for c, _ in t["columns"]] != current:
        return
    for i in range(0, len(t["rows"]), BATCH):
        spacetime(args, "call", "-s", args.server, args.database, f"restore_{name}", json.dumps(t["rows"][i:i + BATCH]))


def through_sql(args, name, t, current, rows):
    flat = [(i, c, k) for i, (c, k) in enumerate(t["columns"]) if k in FLAT and c in current]
    whole = len(flat) == len(current)
    key = t["key"][0] if t["key"] else None
    have = {json.dumps(r[current.index(t["columns"][key][0])]) for r in rows} if key is not None else set()
    orders = []
    for row in t["rows"]:
        if key is not None and json.dumps(row[key]) in have:
            sets = ", ".join(f"{c} = {literal(row[i], k)}" for i, c, k in flat if i != key)
            if sets:
                orders.append(f"UPDATE {name} SET {sets} WHERE {t['columns'][key][0]} = {literal(row[key], t['columns'][key][1])}")
        elif whole and (key is not None or not rows):
            values = ", ".join(literal(row[i], k) for i, _, k in flat)
            orders.append(f"INSERT INTO {name} ({', '.join(c for _, c, _ in flat)}) VALUES ({values})")
    with ThreadPoolExecutor(WORKERS) as pool:
        list(pool.map(lambda q: sql(args, q), orders))


def restore(args):
    data = load(args.file)
    live, able = tables(args), reducers(args)
    only = set(args.only.split(",")) if args.only else None
    skip = set(args.skip.split(",")) if args.skip else set()
    missed, notes = [], []
    for name, t in data["tables"].items():
        if not t["rows"] or name.startswith(SKIP) or (only and name not in only) or name in skip:
            continue
        if name not in live:
            notes.append(f"{name}: {len(t['rows'])} linhas puladas, a tabela não existe mais")
            continue
        current, rows = shape(args, name)
        t, gone = fit(t, current)
        if gone:
            notes.append(f"{name}: colunas que não existem mais foram ignoradas: {', '.join(gone)}")
        if f"restore_{name}" in able:
            through_module(args, name, t, current)
            current, rows = shape(args, name)
        through_sql(args, name, t, current, rows)
        same = {json.dumps(r) for r in shape(args, name)[1]}
        back = sum(json.dumps(r) in same for r in t["rows"])
        print(f"{name}: {back} de {len(t['rows'])} linhas iguais ao backup")
        if back < len(t["rows"]):
            missed.append(f"{name}: {len(t['rows']) - back} linhas diferentes ou faltando")
    if "restore_counters" in able:
        spacetime(args, "call", "-s", args.server, args.database, "restore_counters")
    if notes:
        print("\n".join(["", "Avisos:", *notes]))
    print("\n".join(["", "Atenção:", *missed]) if missed else "\nTudo restaurado.")


def main():
    p = argparse.ArgumentParser(description=HELP, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("action", choices=["dump", "check", "restore"])
    p.add_argument("file", nargs="?")
    p.add_argument("--server")
    p.add_argument("--database", default="nestfeed")
    p.add_argument("--out")
    p.add_argument("--only")
    p.add_argument("--skip")
    p.add_argument("--config")
    args = p.parse_args()
    if args.action == "dump":
        if not (args.server and args.out):
            p.error("dump precisa de --server e --out")
        dump(args)
    elif not args.file:
        p.error("diga o arquivo do backup")
    elif args.action == "check":
        summary(load(args.file))
    else:
        if not args.server:
            p.error("restore precisa de --server")
        restore(args)


if __name__ == "__main__":
    main()
