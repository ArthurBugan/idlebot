import math
import random
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2] / "crates/idlecore-client/assets/models"
W, H, FRAMES = 640, 360, 4
HORIZON = 214
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
SKY = [(18, 16, 44), (34, 26, 72), (66, 38, 98), (116, 54, 108), (176, 82, 100), (226, 128, 92), (250, 182, 110)]
STAR = (478, 46)

GLYPHS = {
    "I": ["XXXXXX", "XXXXXX", "..XX..", "..XX..", "..XX..", "..XX..", "..XX..", "..XX..", "XXXXXX", "XXXXXX"],
    "d": [".....XX", ".....XX", ".....XX", ".XXXXXX", "XXXXXXX", "XX...XX", "XX...XX", "XX...XX", "XXXXXXX", ".XXXXXX"],
    "l": ["XXX", "XXX", ".XX", ".XX", ".XX", ".XX", ".XX", ".XX", ".XX", ".XX"],
    "e": [".......", ".......", ".......", ".XXXXX.", "XXXXXXX", "XX...XX", "XXXXXXX", "XX.....", "XXXXXXX", ".XXXXX."],
    "B": ["XXXXXX.", "XXXXXXX", "XX...XX", "XX...XX", "XXXXXX.", "XXXXXX.", "XX...XX", "XX...XX", "XXXXXXX", "XXXXXX."],
    "o": [".......", ".......", ".......", ".XXXXX.", "XXXXXXX", "XX...XX", "XX...XX", "XX...XX", "XXXXXXX", ".XXXXX."],
    "t": ["......", ".XX...", ".XX...", "XXXXXX", "XXXXXX", ".XX...", ".XX...", ".XX...", ".XXXXX", "..XXXX"],
}
GOLD = [(255, 246, 196), (255, 238, 164), (255, 226, 130), (255, 212, 100), (252, 196, 78), (246, 178, 62), (236, 158, 50), (222, 138, 42), (204, 118, 38), (184, 98, 34)]
INK = (42, 18, 14)


def art(path, box=None):
    im = Image.open(ROOT / path).convert("RGBA")
    return im.crop(box) if box else im


def dusk(im, dark, warm=(0, 0, 0)):
    out = im.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            if a:
                px[x, y] = (min(255, int(r * dark[0]) + warm[0]), min(255, int(g * dark[1]) + warm[1]), min(255, int(b * dark[2]) + warm[2]), a)
    return out


def ramp(colors, t, x, y):
    t = max(0.0, min(0.9999, t)) * (len(colors) - 1)
    i = int(t)
    up = (t - i) * 16 > BAYER[y % 4][x % 4]
    return colors[min(len(colors) - 1, i + up)]


def ridge(seed, base, height, step):
    rng = random.Random(seed)
    phases = [(rng.random() * 6.28, rng.uniform(0.6, 1.4)) for _ in range(4)]
    return [int((base - height * sum(math.sin(x / (step / (n + 1)) * f + p) / (n + 1) for n, (p, f) in enumerate(phases)) / 2) // 2 * 2) for x in range(W)]


def backdrop():
    im = Image.new("RGBA", (W, H))
    px = im.load()
    for y in range(HORIZON + 6):
        for x in range(W):
            px[x, y] = (*ramp(SKY, y / HORIZON, x, y), 255)
    rng = random.Random(4)
    for _ in range(150):
        x, y = rng.randrange(W), int(rng.random() ** 1.6 * 130)
        px[x, y] = rng.choice([(255, 244, 214, 255), (190, 180, 232, 255), (142, 128, 196, 255)])
    for seed, base, height, step, top, low in [(3, 158, 34, 90, (92, 52, 108), (142, 76, 112)), (8, 184, 22, 60, (62, 40, 86), (92, 54, 94)), (15, 204, 12, 34, (38, 32, 62), (48, 40, 66))]:
        line = ridge(seed, base, height, step)
        for x in range(W):
            for y in range(max(0, line[x]), HORIZON + 6):
                px[x, y] = (*ramp([top, low], (y - line[x]) / 46, x, y), 255)
    grass = [(58, 92, 52), (46, 78, 46), (34, 62, 42), (24, 46, 36), (16, 32, 28)]
    for y in range(HORIZON, H):
        for x in range(W):
            px[x, y] = (*ramp(grass, (y - HORIZON) / (H - HORIZON), x, y), 255)
    for _ in range(620):
        x, y = rng.randrange(W - 2), rng.randrange(HORIZON + 3, H - 3)
        tint = rng.choice([(78, 116, 60), (30, 54, 38), (66, 104, 56)])
        k = 1 - 0.55 * (y - HORIZON) / (H - HORIZON)
        for dx, dy in [(0, 0), (1, -1), (2, 0)]:
            px[x + dx, y + dy] = (*(int(c * k) for c in tint), 255)
    return im


def falling_star(im, frame):
    d = ImageDraw.Draw(im)
    x, y = STAR
    glow = Image.new("RGBA", im.size)
    g = glow.load()
    for yy in range(y - 34, y + 35):
        for xx in range(x - 34, x + 35):
            r = math.hypot(xx - x, yy - y) / (30 + frame % 2 * 3)
            if r < 1 and (1 - r) * 13 > BAYER[yy % 4][xx % 4]:
                g[xx, yy] = (255, 214, 150, 90)
    for n in range(110):
        tx, ty = x + n, y - int(n * 0.42)
        if n > 6 and (110 - n) / 110 * 16 > BAYER[ty % 4][tx % 4]:
            for w in range(max(1, 4 - n // 26)):
                g[tx, max(0, ty + w - 1)] = (255, 206, 150, 150)
    im.alpha_composite(glow)
    for r, c in [(9 + frame % 2, (255, 196, 110)), (6, (255, 232, 166)), (3, (255, 255, 240))]:
        d.polygon([(x, y - r), (x + r // 3, y - r // 3), (x + r, y), (x + r // 3, y + r // 3), (x, y + r), (x - r // 3, y + r // 3), (x - r, y), (x - r // 3, y - r // 3)], fill=c)
    for n, (dx, dy) in enumerate([(-22, 14), (-34, 34), (-10, 28), (-50, 24), (-20, 48)]):
        sx, sy, big = x + dx - frame % 2, y + dy + frame % 2, 2 if n % 2 == 0 else 1
        d.polygon([(sx, sy - big - 1), (sx + big, sy), (sx, sy + big + 1), (sx - big, sy)], fill=(255, 226, 158) if (n + frame) % 4 else (255, 255, 240))


def scene(frame):
    im = backdrop()
    falling_star(im, frame)
    far, mid, near = (0.42, 0.42, 0.62), (0.66, 0.58, 0.66), (0.5, 0.46, 0.58)
    pine = art("Objects/Tree/Common/No_Shadow/Pine_Tree.png", (96, 0, 128, 48))
    maple = art("Objects/Tree/Common/No_Shadow/Maple_Tree.png", (0, 48, 32, 96))
    birch = art("Objects/Tree/Common/No_Shadow/Birch_Tree.png", (96, 0, 128, 48))
    fall = art("Objects/Tree/Common/No_Shadow/Maple_Tree.png", (64, 48, 96, 96))
    rng = random.Random(11)
    for x in range(-12, W, 13):
        tree = dusk(pine if rng.random() < 0.6 else maple, far)
        im.alpha_composite(tree.crop((max(0, -x), 0, 32, 48)), (max(0, x), HORIZON - 34 + rng.randrange(8)))
    home = dusk(art("Objects/Exterior/Houses/11.png"), (0.78, 0.66, 0.68), (12, 4, 0))
    im.alpha_composite(home, (462, 164))
    lit = ImageDraw.Draw(im)
    px, src = im.load(), art("Objects/Exterior/Houses/11.png").load()
    for y in range(112):
        for x in range(128):
            r, g, b, a = src[x, y]
            if a and b > r + 12 and b > 90:
                px[462 + x, 164 + y] = (255, 206, 112, 255)
    del lit
    for tree, x, y in [(maple, 64, 196), (birch, 26, 214), (pine, 94, 184), (fall, 592, 206), (pine, 440, 178), (maple, 416, 188), (pine, 4, 186), (birch, 574, 180)]:
        im.alpha_composite(dusk(tree, mid, (6, 0, 0)), (x, y))
    fire = (156, 258)
    glow = Image.new("RGBA", im.size)
    g = glow.load()
    reach = 88 + [0, 3, 1, 4][frame]
    for y in range(fire[1] - 60, min(H, fire[1] + 70)):
        for x in range(fire[0] - 100, fire[0] + 100):
            r = math.hypot(x - fire[0], (y - fire[1] - 6) * 1.7) / reach
            if r < 1 and (1 - r) * 15 > BAYER[y % 4][x % 4]:
                g[x, y] = (255, 168, 72, 62)
    im.alpha_composite(glow)
    for x, y in [(82, 262), (208, 262)]:
        im.alpha_composite(dusk(art("Objects/Tree/Deep_Forest/Big_old_Tree.png", (48, 45, 112, 73)), (0.8, 0.66, 0.6)), (x - 16, y))
    im.alpha_composite(art("Objects/Exterior/Mine_and_Dungeon/bonfire.png", (frame * 16, 0, frame * 16 + 16, 32)), (fire[0] - 8, fire[1] - 18))
    crew = [("Alex", 2, 112, 244, False), ("Lyria", 2, 176, 246, True), ("Josh", 0, 134, 226, False), ("Tori", 0, 160, 224, False)]
    for name, row, x, y, flip in crew:
        body = art(f"Character/Character/Pre-made/{name}/Idle.png", (frame * 32, row * 32, frame * 32 + 32, row * 32 + 32))
        body = body.transpose(Image.Transpose.FLIP_LEFT_RIGHT) if flip else body
        im.alpha_composite(dusk(body, (0.95, 0.84, 0.76), (14, 6, 0)), (x - 8, y - 4))
    bush = art("Objects/Tree/Deep_Forest/bushes.png", (48, 0, 96, 32))
    for n, x in enumerate(range(-20, W, 38)):
        if 214 < x < 392:
            continue
        b = dusk(bush, (near[0], near[1] - n % 3 * 0.06, near[2]))
        im.alpha_composite(b.crop((max(0, -x), 0, 48, 32)), (max(0, x), H - 30 + n * 7 % 9))
    sparks = random.Random(frame)
    for _ in range(9):
        im.putpixel((fire[0] + sparks.randrange(-14, 14), fire[1] - 20 - sparks.randrange(44)), (255, 190, 96, 255))
    return im


def logo(text="IdleBot"):
    width = sum(len(GLYPHS[c][0]) + 2 for c in text) - 2
    im = Image.new("RGBA", (width + 4, 15))
    x, on = 2, set()
    for c in text:
        for y, line in enumerate(GLYPHS[c]):
            on |= {(x + i, y + 2) for i, dot in enumerate(line) if dot == "X"}
        x += len(GLYPHS[c][0]) + 2
    for px, py in on:
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1, 2):
                im.putpixel((px + dx, py + dy), (*INK, 255))
    for px, py in on:
        shade = GOLD[py - 2]
        if (px, py - 1) not in on:
            shade = (255, 254, 230)
        im.putpixel((px, py), (*shade, 255))
    return im


def main():
    out = ROOT / "UI/Login"
    out.mkdir(exist_ok=True)
    sheet = Image.new("RGBA", (W, H * FRAMES))
    for n in range(FRAMES):
        sheet.paste(scene(n), (0, H * n))
    sheet.convert("RGB").quantize(200, dither=Image.Dither.NONE).save(out / "Scene.png", optimize=True)
    logo().save(out / "Logo.png")


main()
