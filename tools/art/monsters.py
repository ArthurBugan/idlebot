from PIL import ImageOps

from pack import BASE, INK, V2, blank, cut, flat, hue, ramp, recolor, save, stack

CHARS = V2 / "Cute_Fantasy_Characters"
DESERT = V2 / "Cute_Fantasy_Desert"
VOLCANO = V2 / "Cute_Fantasy_Volcano/Enemies"
SHROOM = V2 / "Cute_Fantasy_ShroomLands"
FOOT = 6


def grid(cell, idle, walk, attack, hurt, dead, left=False):
    return dict(cell=cell, idle=idle, walk=walk, attack=attack, hurt=hurt, dead=dead, left=left)


def rows(first, count, only=None):
    return ([first, first + 1, first + 2], only or range(count))


def one(row, frames):
    return ([row, row, row], frames)


def slime(cell):
    return grid((cell, cell), one(0, range(4)), one(1, range(8)), one(1, range(8)), one(3, range(4)), one(2, range(8 if cell == 64 else 4)))


GOBLIN48 = grid((48, 48), rows(0, 4), rows(3, 6), rows(6, 6), rows(10, 2), one(9, range(4)))
GOBLIN32 = grid((32, 32), rows(0, 4), rows(3, 6), rows(6, 6), rows(10, 4), one(9, range(4)))
SHROOMLING = grid((16, 32), rows(0, 2), rows(3, 6), rows(6, 6), rows(9, 4), one(12, range(4)))
SKELETON = grid((32, 32), rows(0, 6), rows(3, 6), rows(3, 6), rows(7, 4), one(6, range(4)))
STILL = grid((48, 48), one(0, range(4)), one(0, range(4)), one(0, range(4)), one(0, [0, 1]), one(0, range(4)))
SNAIL = grid((32, 32), ([1, 0, 2], range(2)), ([4, 3, 5], range(2)), ([4, 3, 5], [0, 1, 0, 1]), ([1, 0, 2], [0, 1]), ([1, 0, 2], [0, 0, 0, 0]))
PIG = grid((32, 32), ([1, 0, 2], range(2)), ([4, 3, 5], range(8)), ([4, 3, 5], range(8)), ([13, 12, 14], range(4)), one(8, range(4)), left=True)
VULTURE = grid((48, 48), one(0, range(6)), one(3, [2, 3, 4, 3]), one(3, range(7)), one(6, range(4)), one(5, [0, 1, 2, 3]))
WARRIOR = grid((64, 64), rows(0, 6), rows(3, 6), rows(6, 6), rows(10, 4), one(9, range(4)))
COWLING = grid((48, 48), rows(0, 4), rows(3, 6), rows(6, 6), rows(10, 2), one(9, range(4)))


def orc(swing):
    return dict(cell=(32, 32), idle=rows(0, 6), walk=rows(3, 6), attack=([3, 4, 5], range(swing)), hurt=rows(13, 4), dead=one(12, range(4)), left=False, wide=(64, 64))


def sprout(tone):
    dark, light = tone

    def draw(im):
        box = im.getbbox()
        if not box:
            return im
        x, y = (box[0] + box[2]) // 2, box[1]
        px = im.load()
        for dx, dy, c in [(0, -1, dark), (0, -2, dark), (-1, -3, light), (-2, -4, light), (-3, -4, dark), (1, -3, light), (2, -4, light), (3, -4, dark)]:
            if 0 <= x + dx < im.width and y + dy >= 0:
                px[x + dx, y + dy] = (*c, 255)
        return im

    return draw


def crown(im):
    box = im.getbbox()
    if not box or box[3] - box[1] < 12:
        return im
    x, y = (box[0] + box[2]) // 2, box[1]
    art = ["#...#...#", "#g#.g.#g#", "#gg#g#gg#", "#ggrgrgg#", "#########"]
    tones = {"#": INK[:3], "g": (255, 205, 74), "r": (222, 52, 74)}
    px = im.load()
    for j, line in enumerate(art):
        for i, k in enumerate(line):
            px_y = y - 3 + j
            if k in tones and px_y >= 0:
                px[x - 4 + i, px_y] = (*tones[k], 255)
    return im


def bomb(im):
    box = im.getbbox()
    if not box or box[3] - box[1] < 12:
        return im
    x, y = box[2] - 3, box[1] + 5
    art = ["...y.", "..o..", ".###.", "#w###", "#####", ".###."]
    tones = {"#": (38, 34, 56), "w": (170, 180, 206), "o": (150, 92, 52), "y": (255, 214, 80)}
    px = im.load()
    for j, line in enumerate(art):
        for i, k in enumerate(line):
            if k in tones and 0 <= x + i < im.width and 0 <= y + j < im.height:
                px[x + i, y + j] = (*tones[k], 255)
    return im


def tone(*t):
    return lambda im: ramp(im, t)


BLACK = tone((24, 20, 36), (46, 40, 66), (78, 70, 108), (150, 142, 190))
VIOLET = tone((70, 26, 110), (112, 48, 168), (160, 84, 220), (226, 176, 255))
HIDE = tone((44, 28, 26), (84, 54, 42), (120, 80, 58), (170, 126, 92))
RUBY = lambda im: hue(im, 70, 1.15, 1.0, lambda h, s, v: 260 < h < 330 and s > 0.3)
MOSS = lambda im: hue(im, -170, 0.9, 0.85, lambda h, s, v: 260 < h < 330 and s > 0.3)
GREENED = lambda im: hue(im, 110, 0.8, 0.75, lambda h, s, v: (h < 30 or h > 345) and s > 0.55)
ROSE = lambda im: hue(im, 45, 0.8, 1.2, lambda h, s, v: 250 < h < 330)
SCARLET = lambda im: hue(im, -50, 1.1, 1.0, lambda h, s, v: 30 < h < 70 and s > 0.4)
FROST = lambda im: hue(im, 170, 0.6, 1.1, lambda h, s, v: (h < 40 or h > 330) and s > 0.35)

MED = BASE / "Enemies/Slime/Slime_Medium"
BIG = BASE / "Enemies/Slime/Slime_Big"
GOB = CHARS / "Goblins"
ORC = CHARS / "Orcs"
LING = SHROOM / "Shroomlings"
LEAF = ((38, 110, 52), (110, 196, 74))

MOBS = [
    ("Slime_Green", MED / "Slime_Medium_Green.png", slime(32), 32, []),
    ("Slime_Blue", MED / "Slime_Medium_Blue.png", slime(32), 32, []),
    ("Slime_Pink", MED / "Slime_Medium_Pink.png", slime(32), 32, []),
    ("Slime_Purple", MED / "Slime_Medium_Pink.png", slime(32), 32, [VIOLET]),
    ("Slime_Black", MED / "Slime_Medium_Pink.png", slime(32), 32, [BLACK]),
    ("Slime_Gold", MED / "Slime_Medium_Yellow.png", slime(32), 32, []),
    ("Big_Gold", BIG / "Slime_Big_Yellow.png", slime(64), 48, []),
    ("Big_Green", BIG / "Slime_Big_Green.png", slime(64), 48, []),
    ("Goblin_Spear", GOB / "Goblin_Spearman.png", GOBLIN48, 48, []),
    ("Goblin_Archer", GOB / "Goblin_Archer.png", GOBLIN48, 48, []),
    ("Goblin_Bomber", GOB / "Goblin_Maceman.png", GOBLIN32, 32, [bomb]),
    ("Shroom_Green", LING / "Green_Shroomling.png", SHROOMLING, 32, []),
    ("Shroom_Blue", LING / "Blue_Shroomling.png", SHROOMLING, 32, []),
    ("Shroom_Pink", LING / "Purple_Shroomling.png", SHROOMLING, 32, [ROSE]),
    ("Shroom_Purple", LING / "Purple_Shroomling.png", SHROOMLING, 32, []),
    ("Shroom_Red", LING / "Yellow_Shroomling.png", SHROOMLING, 32, [SCARLET]),
    ("Venom_Shroom", LING / "Small_Alive_Shroomling.png", STILL | dict(cell=(32, 48)), 48, []),
    ("Sprout_Blue", MED / "Slime_Medium_Blue.png", slime(32), 32, [sprout(LEAF)]),
    ("Sprout_Pink", MED / "Slime_Medium_Pink.png", slime(32), 32, [sprout(LEAF)]),
    ("Sprout_Purple", MED / "Slime_Medium_Pink.png", slime(32), 32, [VIOLET, sprout(LEAF)]),
    ("Snail", SHROOM / "Snails/Snail_1.png", SNAIL, 32, []),
    ("Skeleton", BASE / "Enemies/Skeleton/Skeleton.png", SKELETON, 32, []),
    ("Boar", BASE / "Animals/Pig/Pig_01.png", PIG, 32, [HIDE]),
    ("Orc", ORC / "Orc_Peon.png", orc(6), 64, []),
    ("Vulture", DESERT / "Animals/Vulture/Vulture_1.png", VULTURE, 48, []),
    ("Raider", DESERT / "enemies/Desert_Warrior_Atgier_1.png", WARRIOR, 64, []),
    ("Goblin_Shaman", VOLCANO / "Cowling_Mage_1.png", COWLING, 48, [GREENED]),
    ("Boss_King_Slime", BIG / "Slime_Big_Pink.png", slime(64), 64, [crown]),
    ("Boss_Elder", LING / "Big_Alive_Shroomling.png", STILL, 64, [MOSS, crown]),
    ("Boss_Dune", ORC / "Orc_Grunt.png", orc(8), 64, []),
    ("Boss_Hunter", ORC / "Orc_Chief.png", orc(8), 64, []),
    ("Boss_Frost", BIG / "Slime_Big_Blue.png", slime(64), 64, [crown]),
    ("Boss_Colossus", BIG / "Slime_Big_Pink.png", slime(64), 64, [VIOLET, crown]),
    ("Boss_Matriarch", LING / "Big_Alive_Shroomling.png", STILL, 64, [RUBY, crown]),
    ("Boss_Archer", ORC / "Orc_Archer.png", GOBLIN48 | dict(idle=rows(0, 6), hurt=rows(10, 2)), 64, []),
]


def frames(path, g, clip):
    picked, cols = g[clip]
    cell = g["cell"]
    if clip == "attack" and "wide" in g:
        cell = g["wide"]
    return [[flat(cut(path, c * cell[0], r * cell[1], *cell)) for c in cols] for r in picked]


def bake():
    table = []
    for name, path, g, size, paints in MOBS:
        clips = {c: frames(path, g, c) for c in ("idle", "walk", "attack", "hurt", "dead")}
        rest = [f.getbbox() for f in clips["idle"][0]]
        foot = max(b[3] for b in rest)
        tops, notes = [], []
        for clip, views in clips.items():
            drop = 0
            if clip == "attack" and "wide" in g:
                drop = max(f.getbbox()[3] for f in views[0][:1]) - foot
                mid = sum(views[0][0].getbbox()[k] for k in (0, 2)) // 2 - views[0][0].width // 2
            cols = len(views[0])
            out = blank(cols * size, size * 4)
            for row, view in enumerate([0, 2, 1, 1]):
                for col, f in enumerate(views[view]):
                    f = f.copy()
                    big = blank(96, 96)
                    big.paste(f, ((96 - f.width) // 2, 70 - foot - drop))
                    if clip == "dead" and name in ("Venom_Shroom", "Snail", "Boss_Elder", "Boss_Matriarch", "Vulture"):
                        box = big.getbbox()
                        part = big.crop(box)
                        tall = max(3, round(part.height * (1 - 0.25 * col)))
                        big = blank(96, 96)
                        big.paste(part.resize((part.width, tall), 0), (box[0], 70 - tall))
                    if g["walk"] == STILL["walk"] and clip in ("walk", "attack"):
                        box = big.getbbox()
                        part = big.crop(box)
                        wide, tall = [(0, 0), (4, -5), (-4, 5), (0, 1)][col]
                        big = blank(96, 96)
                        part = part.resize((part.width + wide, part.height + tall), 0)
                        big.paste(part, (box[0] - wide // 2, 70 - part.height - (2 if col == 2 else 0)))
                    for paint in paints:
                        big = paint(big)
                    side = (row == 3) != g["left"]
                    if view == 1 and side:
                        big = ImageOps.mirror(big)
                    top = 70 + FOOT - size
                    part = big.crop(((96 - size) // 2, top, (96 - size) // 2 + size, top + size))
                    out.paste(part, (col * size, row * size))
                    if clip == "idle" and part.getbbox():
                        tops.append(part.getbbox()[1])
            save(out, f"Mobs/{name}/{clip.title()}.png")
            notes.append(cols)
        table.append((name, size, notes, round(1 - min(tops) / size, 2)))
    return table


if __name__ == "__main__":
    for t in bake():
        print(t)
