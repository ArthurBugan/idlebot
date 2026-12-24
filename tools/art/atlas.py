from pack import INK, OUT, ROOT, blank, save

RUST = ROOT / "crates/idlecore-client/src/art/table.rs"
RIM = (249, 230, 207, 255)
_books = {}


class Atlas:
    def __init__(self, name, width=512):
        self.name, self.width, self.parts = name, width, {}

    def add(self, key, im, trim=False):
        assert key not in self.parts, key
        if trim:
            im = trimmed(im)
        assert im.getbbox(), f"{key} is empty"
        self.parts[key] = im

    def bake(self):
        x = y = tall = 0
        spots = {}
        for key, im in sorted(self.parts.items(), key=lambda p: (-p[1].height, p[0])):
            if x + im.width > self.width:
                x, y, tall = 0, y + tall + 1, 0
            spots[key] = (x, y, im.width, im.height)
            x, tall = x + im.width + 1, max(tall, im.height)
        sheet = blank(self.width, y + tall)
        for key, (px, py, _, _) in spots.items():
            sheet.paste(self.parts[key], (px, py))
        save(sheet, f"{self.name}.png")
        _books[self.name] = dict(sorted(spots.items()))


def trimmed(im):
    box = im.getbbox()
    return im.crop(box) if box else im


def write_table():
    RUST.parent.mkdir(parents=True, exist_ok=True)
    lines = []
    for name, spots in _books.items():
        lines.append(f'pub const {name.upper()}_PNG: &str = "models/cf/{name}.png";')
        lines.append(f"pub const {name.upper()}: [(&str, [u32; 4]); {len(spots)}] = [")
        lines += [f'    ("{k}", [{x}, {y}, {w}, {h}]),' for k, (x, y, w, h) in spots.items()]
        lines.append("];")
        lines.append("")
    RUST.write_text("\n".join(lines).rstrip() + "\n")
    return {n: len(s) for n, s in _books.items()}


def ring(im, color):
    src, out = im.load(), im.copy()
    px = out.load()
    for y in range(im.height):
        for x in range(im.width):
            near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            if src[x, y][3] == 0 and any(0 <= a < im.width and 0 <= b < im.height and src[a, b][3] for a, b in near):
                px[x, y] = color
    return out


def framed(im, pad):
    out = blank(im.width + pad * 2, im.height + pad * 2)
    out.paste(im, (pad, pad))
    return out


def centered(im, w, h, bottom=False):
    out = blank(w, h)
    out.paste(im, ((w - im.width) // 2, h - im.height if bottom else (h - im.height) // 2))
    return out


def icon(im, ink=False):
    im = trimmed(im)
    im = ring(framed(im, 1), INK) if ink else im
    im = ring(framed(im, 1), RIM)
    side = max(16, im.width, im.height)
    return centered(im, side, side)


def drawn(rows, colors):
    im = blank(max(len(r) for r in rows), len(rows))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c in colors:
                im.putpixel((x, y), (*colors[c], 255))
    return im
