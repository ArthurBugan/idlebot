from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / "crates/idlecore-client/assets/models"
V2 = MODELS / "v2"
BASE = V2 / "Cute_Fantasy"
OUT = MODELS / "cf"
SHADOW_ALPHA = 200
INK = (14, 7, 27, 255)

_cache = {}


def sheet(path):
    path = Path(path)
    if path not in _cache:
        _cache[path] = Image.open(path).convert("RGBA")
    return _cache[path]


def cut(path, x, y, w, h):
    return sheet(path).crop((x, y, x + w, y + h))


def blank(w, h):
    return Image.new("RGBA", (w, h))


def flat(im):
    out = im.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            if px[x, y][3] < SHADOW_ALPHA:
                px[x, y] = (0, 0, 0, 0)
    return out


def recolor(im, table):
    out = im.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            c = px[x, y]
            if c[3] and c[:3] in table:
                px[x, y] = (*table[c[:3]], c[3])
    return out


def ramp(im, tones, keep=(INK[:3],)):
    out = im.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            if a == 0 or (r, g, b) in keep or (r, g, b) == (0, 0, 0):
                continue
            k = (0.299 * r + 0.587 * g + 0.114 * b) / 255
            px[x, y] = (*tones[min(int(k * len(tones)), len(tones) - 1)], a)
    return out


def hue(im, shift, sat=1.0, val=1.0, only=None):
    import colorsys

    out = im.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            if a == 0:
                continue
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            if only and not only(h * 360, s, v):
                continue
            h, s, v = (h + shift / 360) % 1, min(s * sat, 1), min(v * val, 1)
            px[x, y] = (*(round(c * 255) for c in colorsys.hsv_to_rgb(h, s, v)), a)
    return out


def stack(*layers):
    out = layers[0].copy()
    for im in layers[1:]:
        if im is not None:
            out.alpha_composite(im)
    return out


def save(im, rel):
    path = OUT / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    im.save(path, optimize=True)
