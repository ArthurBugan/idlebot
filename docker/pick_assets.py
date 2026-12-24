import os, re, shutil, sys

src, assets, out = sys.argv[1:4]
code = ""
for folder, _, files in os.walk(src):
    if os.path.basename(folder) == "gen":
        continue
    for f in files:
        if f.endswith(".rs") and f not in ("tests.rs", "asset_paths.rs"):
            text = open(os.path.join(folder, f)).read()
            code += re.split(r"#\[cfg\(test\)\]\n(?:pub(?:\([^)]*\))? )?mod \w+ \{", text)[0] + "\n"

rules, exact = [re.compile(r"audio/(sfx|music)/[^/]+\.ogg")], set()
for lit in set(re.findall(r'"((?:models|fonts|audio)/[^"\n]+)"', code)):
    if "{" in lit or lit.endswith("/"):
        if len(lit.split("{")[0].split("/")) > 2:
            body = ".*".join(re.escape(p) for p in re.split(r"\{[^}]*\}", lit))
            rules.append(re.compile(body + (r".*" if lit.endswith("/") else "")))
    elif re.search(r"\.\w+$", lit):
        exact.add(lit)

for tail in set(re.findall(r'"(?:\.\./)+([^"{\n]+\.png)"', code)):
    rules.append(re.compile(r"models/.*/" + re.escape(tail)))

missing = sorted(e for e in exact if not os.path.exists(os.path.join(assets, e)))
if missing:
    sys.exit("assets named in the code but not on disk: " + ", ".join(missing))

count = size = 0
for folder, _, files in os.walk(assets):
    for f in files:
        full = os.path.join(folder, f)
        rel = os.path.relpath(full, assets)
        if not f.endswith((".png", ".ogg", ".ttf", ".otf")) or not (rel in exact or any(r.fullmatch(rel) for r in rules)):
            continue
        os.makedirs(os.path.dirname(os.path.join(out, rel)), exist_ok=True)
        shutil.copy2(full, os.path.join(out, rel))
        count, size = count + 1, size + os.path.getsize(full)
print(f"{count} assets, {size / 1e6:.1f} MB")
if count < 300:
    sys.exit("too few assets picked")
