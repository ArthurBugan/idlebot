import colorsys
import os
import sys

from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "crates", "idlecore-client", "assets", "models")
ENEMY = os.path.join(ROOT, "Enemy")
PAD = 48
INK = (28, 14, 24)

P = {
    "k": INK,
    "g": (255, 214, 74), "G": (214, 146, 36), "y": (255, 244, 170),
    "r": (232, 52, 62), "R": (150, 24, 48), "p": (255, 150, 190),
    "w": (250, 250, 255), "s": (206, 210, 226), "S": (140, 146, 176),
    "i": (170, 236, 255), "I": (84, 170, 240), "J": (40, 96, 190),
    "v": (206, 150, 255), "V": (146, 84, 220), "U": (92, 44, 150),
    "n": (126, 118, 140), "N": (84, 76, 100), "M": (54, 48, 70),
    "b": (178, 122, 78), "B": (118, 74, 50), "D": (76, 46, 36),
    "l": (150, 220, 96), "L": (72, 156, 70), "e": (36, 96, 58),
    "o": (255, 170, 70), "O": (222, 104, 36),
    "t": (246, 232, 204), "T": (214, 186, 146), "q": (160, 126, 96),
}

STAMPS = {
    "crown": [
        "..k...k...k..",
        ".kgk.kyk.kgk.",
        ".kggkgggkggk.",
        ".kgrggpggrgk.",
        ".kGGGGGGGGGk.",
        "..kkkkkkkkk..",
    ],
    "rocks": [
        "......kk.......",
        "..kk.kvVk..kk..",
        ".kvVkkvVkkkvVk.",
        ".kvVVkvVUkvVUk.",
        "kknnnnnnnnnnnkk",
        "knNNnnNNnnNNnMk",
        ".kMMNNMMNNMMMk.",
    ],
    "icecrown": [
        "......k......",
        "..k..kik..k..",
        ".kik.kik.kik.",
        ".kiIkiwikIik.",
        ".kIIIiiiIIIk.",
        "..kJJJJJJJk..",
    ],
    "sprigs": [
        "...kk....kk....",
        "..krrk..kppk...",
        "..krrk.kkppkkk.",
        "...ktkkttkttkok",
        "...kttktTkTtkk.",
        "....kkkkkkkkk..",
    ],
    "flowers": [
        "....kk..kk....",
        "..kkppkkyyk.k.",
        ".kpykppkyokkpk",
        ".kppllkLyyklpk",
        "..kkeLLeLLekk.",
    ],
    "turban": [
        "....kkkkkk....",
        "..kkwwttttkk..",
        ".kwwttTTtttTk.",
        ".kttTTTIITTTk.",
        "..kkqqqqqqkk..",
    ],
    "pelt": [
        "..kk......kk..",
        ".kSsk....ksSk.",
        ".kSssskksssSk.",
        ".kSssssssssSk.",
        ".kSSssSSssSSk.",
        ".kSkSSSSSSkSk.",
    ],
    "horns": [
        "k............k",
        "kik........kik",
        "kIik.kkkk.kiIk",
        ".kIikiwwikiIk.",
        "..kIiiIIiiIk..",
        "...kJJJJJJk...",
    ],
    "beard": [
        "ktttttttk",
        "kttwttttk",
        ".kttttTk.",
        ".ktttTTk.",
        "..kttTk..",
        "...kTk...",
    ],
    "tusk": ["w..w"],
}


def stamp(img, name, cx, bottom, flip=False):
    rows = STAMPS[name]
    w = max(len(r) for r in rows)
    x0, y0 = cx - w // 2, bottom - len(rows)
    for j, row in enumerate(rows):
        row = row.ljust(w, ".")
        for i, ch in enumerate(row[::-1] if flip else row):
            x, y = x0 + i, y0 + j
            if ch != "." and 0 <= x < img.width and 0 <= y < img.height:
                img.putpixel((x, y), P[ch] + (255,))


def tone(img, fn):
    out = img.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            if a:
                h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
                h, s, v = fn(h, s, v)
                px[x, y] = tuple(round(c * 255) for c in colorsys.hsv_to_rgb(h % 1, min(max(s, 0), 1), min(max(v, 0), 1))) + (a,)
    return out


def between(h, a, b):
    return a <= h <= b if a <= b else h >= a or h <= b


def recolor(rules):
    def fn(h, s, v):
        if s < 0.12 or v < 0.16:
            return h, s, v
        for a, b, nh, ks, kv in rules:
            if between(h, a, b):
                return nh, s * ks, v * kv
        return h, s, v
    return fn


def head(frame, inside):
    box = frame.getbbox()
    if not box:
        return None
    top = box[1]
    cols = [x for x in range(frame.width) for y in range(top, min(top + inside, frame.height)) if frame.getpixel((x, y))[3]]
    return (min(cols) + max(cols) + 1) // 2, top


BOSSES = {
    "King_Slime": ("Slimes/Pink/Slime", 32, recolor([(0.8, 0.1, 0.93, 1.5, 0.96)]), [("crown", 2, 0)], ["Idle", "Walk", "Damage", "Dead"]),
    "Mushroom_Elder": ("Myconid/Green", 32, recolor([(0.2, 0.5, 0.09, 0.75, 0.8)]), [("sprigs", 3, 0), ("beard", 19, 0)], ["Idle", "Walk", "Attack", "Damage", "Dead"]),
    "Dune_Bomber": ("Goblins/Bomb_Goblin", 32, recolor([(0.2, 0.45, 0.08, 0.75, 1.25), (0.95, 0.04, 0.58, 0.8, 1.0)]), [("turban", 4, 0)], ["Idle_bomb", "Walk_bomb", "Throw_a_bomb", "Damage", "Dead"]),
    "Taiga_Hunter": ("Goblins/Spear_Goblin", 32, recolor([(0.2, 0.45, 0.5, 0.45, 0.85), (0.0, 0.1, 0.6, 0.6, 0.9)]), [("pelt", 4, 0)], ["Idle", "Walk", "Spear", "Damage", "Dead"]),
    "Frost_Sprout": ("Sprout_Slime/Blue", 16, recolor([(0.2, 0.52, 0.53, 0.55, 1.35), (0.52, 0.7, 0.55, 0.6, 1.2)]), [("icecrown", 3, 0)], ["Idle", "Walk", "Damage", "Dead"]),
    "Mountain_Colossus": ("Slimes/Pupple/Slime", 32, recolor([(0.6, 0.99, 0.72, 0.35, 0.72)]), [("rocks", 4, 0)], ["Idle", "Walk", "Damage", "Dead"]),
    "Red_Matriarch": ("Myconid/Red", 32, recolor([(0.45, 0.6, 0.93, 0.7, 0.8), (0.9, 0.05, 0.97, 1.1, 1.0)]), [("flowers", 2, 0)], ["Idle", "Walk", "Attack", "Damage", "Dead"]),
    "Eternal_Archer": ("Goblins/Archer_Goblin", 32, recolor([(0.2, 0.45, 0.56, 0.5, 1.1), (0.0, 0.1, 0.7, 0.7, 0.9), (0.5, 0.7, 0.54, 0.7, 1.25)]), [("horns", 5, 0)], ["Idle", "Walk", "Bow", "Damage", "Dead"]),
}


def boss_sheet(src, cell, fn, parts):
    base = Image.open(src).convert("RGBA")
    cols, rows = base.width // cell, base.height // 32
    out = Image.new("RGBA", (cols * PAD, rows * PAD))
    for r in range(rows):
        for c in range(cols):
            f = base.crop((c * cell, r * 32, (c + 1) * cell, (r + 1) * 32))
            at = head(f, 5)
            f = tone(f, fn)
            canvas = Image.new("RGBA", (PAD, PAD))
            ox = (PAD - cell) // 2
            canvas.paste(f, (ox, 12), f)
            box = f.getbbox()
            if at and box[3] - box[1] > 6:
                for name, sink, dx in parts:
                    if name == "beard" and r == 1:
                        continue
                    lean = {2: 1, 3: -1}.get(r, 0) * (2 if name == "beard" else 0)
                    stamp(canvas, name, at[0] + ox + dx + lean, at[1] + 12 + sink, r == 3)
            out.paste(canvas, (c * PAD, r * PAD))
    return out


def save(img, *path):
    full = os.path.join(ENEMY, *path)
    os.makedirs(os.path.dirname(full), exist_ok=True)
    img.save(full, optimize=True)


def cells(path, size):
    img = Image.open(os.path.join(ROOT, path)).convert("RGBA")
    return lambda c, r: img.crop((c * size, r * size, (c + 1) * size, (r + 1) * size))


def grid(rows):
    out = Image.new("RGBA", (len(rows[0]) * 32, len(rows) * 32))
    for r, row in enumerate(rows):
        for c, f in enumerate(row):
            out.paste(f, (c * 32, r * 32))
    return out


def flipped(f):
    return f.transpose(Image.FLIP_LEFT_RIGHT)


def white(f, k):
    return tone(f, lambda h, s, v: (h, s * (1 - k), v + (1 - v) * k))


def beast(name, down, up, left, attack, down_rest, fn, extra=None):
    def dress(frames, side):
        out = []
        for f in frames:
            f = tone(f, fn)
            if extra:
                extra(f, side)
            out.append(f)
        return out

    def rows(d, u, l):
        l = dress(l, "left")
        return [dress(d, "down"), dress(u, "up"), [flipped(f) for f in l], l]

    walk = rows(down, up, left)
    save(grid(walk), name, "Walk.png")
    save(grid([[r[0], r[0], r[2 % len(r)], r[2 % len(r)]] for r in walk]), name, "Idle.png")
    save(grid(rows(down, up, attack)), name, "Attack.png")
    save(grid([[white(r[0], k) for k in (0.8, 0.5, 0.3, 0.0)] for r in walk]), name, "Damage.png")
    rest = dress(down_rest, "up")
    fall = [faded(f, i) for i, f in enumerate(rest)]
    turned = [flipped(f) for f in fall]
    save(grid([fall, turned, turned, fall]), name, "Dead.png")


def faded(f, i):
    out = f.copy()
    a = out.getchannel("A").point(lambda v: v * (4 - i) // 4)
    out.putalpha(a)
    return out


def red_eye(f, side):
    box = f.getbbox()
    if not box or side == "up":
        return
    px = f.load()
    dark = [(x, y) for y in range(box[1], box[1] + 9) for x in range(box[0] + 1, box[2] - 1) if 0 < y < 31 and px[x, y][3] and sum(px[x, y][:3]) < 120 and all(px[x + dx, y][3] and sum(px[x + dx, y][:3]) > 170 for dx in (-1, 1))]
    for x, y in dark[:2]:
        px[x, y] = P["r"] + (255,)


def tusks(f, side):
    box = f.getbbox()
    if not box or side == "up":
        return
    if side == "left":
        for dx, dy in ((1, 7), (0, 6)):
            f.putpixel((box[0] + dx, box[1] + dy), P["w"] + (255,))
    else:
        mid = (box[0] + box[2]) // 2
        for dx in (-3, 2):
            for dy in (0, 1):
                f.putpixel((mid + dx, box[1] + 11 + dy), P["w"] + (255,))


def beasts():
    dog = cells("Animals/Pets/Dogs/9/1.png", 32)
    row = lambda g, r, n=4: [g(c, r) for c in range(n)]
    wolf = lambda h, s, v: (0.62, min(s, 0.18) + 0.1, v * 0.86)
    beast("Wolf", row(dog, 1), row(dog, 2), row(dog, 0), row(dog, 5), [dog(c, 10) for c in range(4)], wolf, red_eye)
    pig = cells("Animals/Farm/Pig/Pig_Pink.png", 32)
    boar = lambda h, s, v: (h, s, v) if v < 0.2 else (0.06, 0.48, v * 0.55)
    beast("Boar", row(pig, 1), row(pig, 2), row(pig, 0), row(pig, 5), row(pig, 3), boar, tusks)
    hip = cells("Animals/Forest/Hippo/hippo.png", 32)
    side = [flipped(f) for f in row(hip, 1)]
    mouth = [flipped(f) for f in row(hip, 3)]
    beast("Hippo", side, [flipped(f) for f in side], side, mouth, [flipped(f) for f in row(hip, 2)], lambda h, s, v: (0.78, s * 1.1, v * 1.05))
    crow = cells("Animals/Forest/Crow/Crow.png", 32)
    fly = row(crow, 2)
    dive = [crow(c, 0) for c in (1, 2, 2, 1)]
    beast("Crow", fly, [flipped(f) for f in fly], fly, dive, [crow(c, 0) for c in (1, 2, 3, 4)], lambda h, s, v: (0.72, 0.45, min(1, v * 1.5)) if v > 0.12 and not between(h, 0.95, 0.12) else (h, s, v))


def pirate():
    img = Image.open(os.path.join(ROOT, "Character", "NPC'S", "Pirate", "Premade", "Cedric", "Walk.png")).convert("RGBA")
    f = [img.crop((c * 32, 0, c * 32 + 32, 32)) for c in range(24)]
    down, up, right, left = f[0:6], f[6:12], f[12:18], f[18:24]
    blade = {
        0: [(22, 20), (23, 19), (24, 18), (25, 17), (26, 16)],
        1: [(9, 20), (8, 19), (7, 18), (6, 17), (5, 16)],
        2: [(22, 21), (23, 20), (24, 19), (25, 18), (26, 17)],
        3: [(9, 21), (8, 20), (7, 19), (6, 18), (5, 17)],
    }

    def armed(frame, r, swing):
        out = frame.copy()
        for i, (x, y) in enumerate(blade[r]):
            y += [0, -4, 0, i * 2, i * 2, 0][swing]
            for d, c in ((-1, INK), (1, INK), (0, P["w"] if i else P["G"])):
                if 0 <= y + d < 32 and (d == 0 or not out.getpixel((x, y + d))[3]):
                    out.putpixel((x, y + d), c + (255,))
        return out

    rows = [down, up, right, left]
    save(grid([[armed(x, r, 0) for x in row] for r, row in enumerate(rows)]), "Pirate", "Walk.png")
    save(grid([[armed(row[0], r, 0)] * 2 + [armed(row[3], r, 0)] * 2 for r, row in enumerate(rows)]), "Pirate", "Idle.png")
    save(grid([[armed(row[0], r, i) for i in range(6)] for r, row in enumerate(rows)]), "Pirate", "Attack.png")
    save(grid([[white(armed(row[0], r, 0), k) for k in (0.8, 0.5, 0.3, 0.0)] for r, row in enumerate(rows)]), "Pirate", "Damage.png")
    down_for_good = [[faded(armed(row[0], r, 0).rotate(-22 * i * (-1 if r == 3 else 1), Image.NEAREST, center=(16, 25)), max(0, i - 1)) for i in range(4)] for r, row in enumerate(rows)]
    save(grid(down_for_good), "Pirate", "Dead.png")


def shaman():
    fn = recolor([(0.2, 0.45, 0.76, 0.7, 0.95), (0.95, 0.04, 0.47, 0.9, 1.0)])
    for name in ("Idle", "Walk", "Damage", "Dead"):
        img = tone(Image.open(os.path.join(ENEMY, "Goblins", "Bomb_Goblin", name + ".png")).convert("RGBA"), fn)
        cols = img.width // 32
        for r in range(4):
            for c in range(cols):
                f = img.crop((c * 32, r * 32, c * 32 + 32, r * 32 + 32))
                box = f.getbbox()
                if not box or box[3] - box[1] < 14:
                    continue
                x = {0: 7, 1: 24, 2: 24, 3: 7}[r]
                foot = box[3]
                for y in range(foot - 17, foot):
                    f.putpixel((x, y), (P["b"] if y % 3 else P["B"]) + (255,))
                for dx, dy, ch in ((0, -19, "y"), (-1, -18, "l"), (1, -18, "l"), (0, -18, "w"), (0, -17, "L"), (-1, -19, "k"), (1, -19, "k"), (0, -20, "k")):
                    f.putpixel((x + dx, max(0, foot + dy)), P[ch] + (255,))
                img.paste(f, (c * 32, r * 32))
        save(img, "Shaman", name + ".png")


def main():
    for name, (src, cell, fn, parts, sheets) in BOSSES.items():
        for sheet in sheets:
            save(boss_sheet(os.path.join(ENEMY, src, sheet + ".png"), cell, fn, parts), "Bosses", name, sheet + ".png")
    beasts()
    pirate()
    shaman()


if __name__ == "__main__":
    sys.exit(main())
