import argparse
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import characters as C

OUTLINE = C.OUTLINE
WOOD = ((206, 152, 98), (156, 104, 62), (104, 66, 42))
DARK_WOOD = ((150, 104, 70), (104, 68, 46), (66, 42, 34))
STONE = ((206, 204, 214), (150, 148, 166), (98, 96, 118))
LEAF = ((150, 214, 96), (88, 168, 74), (46, 112, 64))
STRAW = ((252, 226, 130), (226, 180, 80), (170, 120, 54))
WHITE = (255, 255, 255)

MATERIALS = {
    "Wood": ((214, 162, 104), (164, 110, 64), (108, 70, 44)),
    "Copper": ((252, 182, 120), (218, 120, 66), (150, 72, 46)),
    "Iron": ((234, 238, 244), (172, 178, 194), (108, 112, 132)),
    "Gold": ((255, 240, 140), (244, 192, 52), (182, 120, 32)),
    "Platinum": ((244, 252, 255), (190, 222, 238), (118, 150, 182)),
    "Crimson": ((255, 128, 116), (214, 44, 62), (132, 22, 46)),
    "Frost": ((214, 248, 255), (122, 202, 242), (60, 130, 204)),
    "Shadow": ((176, 136, 226), (112, 72, 174), (62, 38, 112)),
    "Fairy": ((255, 204, 242), (240, 142, 212), (178, 82, 170)),
    "Obsidian": ((116, 106, 156), (58, 50, 92), (30, 24, 52)),
}
MATERIAL_DIRS = ["1._Wood", "2._Cooper", "3._Iron", "4._Gold", "5._Platinum", "6._Crimson", "7._Frost", "8._Shadow", "9._Fairy", "9._Obsidian"]


def blob(f, cx, cy, rx, ry, ramp, light=(-0.5, -0.7)):
    for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
            if dx * dx + dy * dy > 1.0:
                continue
            lit = -(dx * light[0] + dy * light[1])
            f.put(x, y, ramp[0] if lit < -0.35 else (ramp[1] if lit < 0.45 else ramp[2]))


def box(f, x0, y0, x1, y1, ramp):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            edge_l, edge_t = x == x0, y == y0
            edge_r, edge_b = x == x1, y == y1
            f.put(x, y, ramp[0] if (edge_t or edge_l) and not (edge_r or edge_b) else (ramp[2] if edge_r or edge_b else ramp[1]))


def stroke(f, pts, col, thick=1):
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        f.line(x0, y0, x1, y1, col, thick)


def done(f, keep=()):
    f.outline(OUTLINE, keep)
    return f


def handle(f, a, b, ramp=WOOD):
    f.line(a[0], a[1], b[0], b[1], ramp[1])
    f.line(a[0] + 1, a[1], b[0] + 1, b[1], ramp[2])


def icon_sword(m):
    f = C.Frame(16, 16)
    for i in range(10):
        x, y = 4 + i, 11 - i
        f.put(x, y, m[1])
        f.put(x + 1, y, m[2])
        f.put(x, y - 1, m[0])
    f.put(14, 1, m[0])
    f.line(2, 9, 6, 13, DARK_WOOD[0] if m is MATERIALS["Wood"] else m[2])
    f.put(3, 12, DARK_WOOD[1])
    f.put(2, 13, DARK_WOOD[2])
    f.put(1, 14, m[1])
    return done(f)


def icon_axe(m):
    f = C.Frame(16, 16)
    handle(f, (3, 14), (11, 3))
    for y in range(2, 10):
        for x in range(9, 15):
            d = (x - 9) ** 2 / 36 + (y - 5.5) ** 2 / 16
            if d <= 1.0 and not (x < 11 and 4 <= y <= 7 and False):
                f.put(x, y, m[0] if x == 14 or y < 4 else (m[1] if x > 11 else m[2]))
    f.line(14, 2, 14, 9, m[0])
    return done(f)


def icon_pickaxe(m):
    f = C.Frame(16, 16)
    handle(f, (3, 14), (10, 6))
    pts = [(2, 4), (5, 3), (8, 3), (11, 5), (13, 8), (14, 11)]
    stroke(f, pts, m[1])
    stroke(f, [(x, y + 1) for x, y in pts[1:-1]], m[2])
    f.put(2, 4, m[0])
    f.put(14, 11, m[0])
    f.put(7, 2, m[0])
    f.put(8, 2, m[0])
    return done(f)


def icon_hoe(m):
    f = C.Frame(16, 16)
    handle(f, (2, 14), (11, 5))
    box(f, 11, 3, 13, 9, m)
    f.put(10, 4, m[1])
    return done(f)


def icon_shovel(m):
    f = C.Frame(16, 16)
    handle(f, (2, 14), (8, 8))
    f.line(1, 13, 3, 15, DARK_WOOD[1])
    for y in range(1, 10):
        for x in range(7, 16):
            u = (x - 11.5 + y - 4.5) / 2
            v = (x - 11.5 - (y - 4.5)) / 2
            if (u / 3.2) ** 2 + (v / 2.2) ** 2 <= 1.0:
                f.put(x, y, m[0] if u < -1 else (m[1] if u < 1.5 else m[2]))
    return done(f)


def icon_sickle(m):
    f = C.Frame(16, 16)
    handle(f, (2, 14), (6, 10))
    for k in range(26):
        a = math.radians(200 + k * 6.2)
        for r in (5.0, 5.8):
            f.put(9 + math.cos(a) * r, 7 + math.sin(a) * r, m[1] if r < 5.5 else m[2])
        f.put(9 + math.cos(a) * 4.2, 7 + math.sin(a) * 4.2, m[0])
    return done(f)


def icon_bow(m):
    f = C.Frame(16, 16)
    for k in range(40):
        a = math.radians(-90 + k * 90 / 39)
        x, y = 2 + math.cos(a) * 11, 13 + math.sin(a) * 11
        f.put(x, y, m[1])
        f.put(x - 0.7, y + 0.7, m[2])
    f.line(2, 2, 13, 13, (240, 236, 220))
    f.put(7, 5, WOOD[2])
    f.put(10, 8, WOOD[2])
    return done(f, keep=((240, 236, 220),))


def icon_helmet(m):
    f = C.Frame(16, 16)
    for y in range(3, 12):
        for x in range(2, 14):
            dx, dy = (x + 0.5 - 8) / 6, (y + 0.5 - 10) / 7
            if dx * dx + dy * dy <= 1.0:
                f.put(x, y, m[0] if dx + dy < -0.7 else (m[1] if dx < 0.4 else m[2]))
    f.rect(2, 11, 13, 12, m[2])
    f.rect(3, 11, 12, 11, m[1])
    f.rect(5, 8, 10, 9, OUTLINE)
    f.line(8, 3, 8, 7, m[0])
    return done(f)


def icon_chest(m):
    f = C.Frame(16, 16)
    for y in range(2, 15):
        w = 6 if y < 5 else (5 if y < 11 else 4)
        for x in range(8 - w, 8 + w):
            f.put(x, y, m[0] if x < 8 - w + 2 else (m[1] if x < 8 + w - 2 else m[2]))
    for y in range(2, 5):
        for x in range(6, 10):
            f.px.pop((x, y), None)
    f.line(8, 6, 8, 13, m[2])
    f.line(4, 10, 11, 10, m[2])
    return done(f)


def icon_legs(m):
    f = C.Frame(16, 16)
    box(f, 3, 2, 12, 5, m)
    box(f, 3, 6, 7, 14, m)
    box(f, 8, 6, 12, 14, m)
    f.line(4, 3, 11, 3, m[2])
    return done(f)


def icon_boots(m):
    f = C.Frame(16, 16)
    for ox in (1, 8):
        box(f, ox + 1, 3, ox + 4, 11, m)
        box(f, ox + 1, 10, ox + 6, 13, m)
        f.line(ox + 1, 6, ox + 4, 6, m[2])
    return done(f)


def icon_arrow():
    f = C.Frame(16, 16)
    f.line(3, 13, 12, 4, WOOD[1])
    for p, c in (((12, 2), STONE[0]), ((13, 3), STONE[1]), ((14, 2), STONE[1]), ((13, 1), STONE[0]), ((12, 4), STONE[2])):
        f.put(*p, c)
    for k in range(3):
        f.put(2 + k, 11 + k, (240, 80, 70))
        f.put(1 + k, 12 + k, (250, 240, 230))
    return done(f)


def icon_watering_can():
    f = C.Frame(16, 16)
    blob(f, 7, 10, 5, 4, MATERIALS["Copper"])
    f.line(11, 9, 15, 5, MATERIALS["Copper"][2])
    f.put(15, 4, MATERIALS["Copper"][0])
    stroke(f, [(3, 8), (3, 5), (5, 3), (9, 3), (11, 5), (11, 7)], MATERIALS["Copper"][2])
    return done(f)


GEAR = {
    "Sword": icon_sword, "Axe": icon_axe, "Pickaxe": icon_pickaxe, "Hoe": icon_hoe,
    "Shovel": icon_shovel, "Sickle": icon_sickle, "Bow": icon_bow, "Helmet": icon_helmet,
    "Chestplate": icon_chest, "Leggings": icon_legs, "Boots": icon_boots,
}


def wheat(stage):
    f = C.Frame(16, 16)
    h = [4, 8, 12][stage]
    for i, x in enumerate((5, 8, 11)):
        top = 15 - h + (i % 2)
        f.line(x, 15, x, top, LEAF[1] if stage < 2 else STRAW[2])
        if stage == 0:
            f.put(x - 1, top + 1, LEAF[0])
            f.put(x + 1, top + 2, LEAF[2])
        else:
            for k in range(3 if stage == 1 else 5):
                f.put(x - 1, top + k, LEAF[0] if stage == 1 else STRAW[0])
                f.put(x + 1, top + k + 1, LEAF[2] if stage == 1 else STRAW[1])
    return done(f)


def grass_tuft(mature):
    f = C.Frame(16, 16)
    for i, (x, hgt, lean) in enumerate(((4, 7, -2), (7, 11, -1), (9, 12, 1), (12, 8, 2), (6, 6, 0))):
        if not mature:
            hgt = hgt // 2 + 1
        f.line(x, 15, x + lean, 15 - hgt, LEAF[i % 3])
    if mature:
        for x, y in ((5, 8), (9, 3), (13, 7)):
            f.put(x, y, STRAW[0])
    return done(f)


def seed():
    f = C.Frame(16, 16)
    for cx, cy in ((6, 9), (10, 7), (9, 11)):
        blob(f, cx, cy, 2.2, 1.6, ((236, 200, 140), (196, 150, 92), (140, 98, 60)))
    return done(f)


def rock(w=16, h=16):
    f = C.Frame(w, h)
    blob(f, w / 2, h * 0.62, w * 0.4, h * 0.32, STONE)
    f.put(int(w * 0.35), int(h * 0.5), WHITE)
    f.line(int(w * 0.5), int(h * 0.55), int(w * 0.65), int(h * 0.75), STONE[2])
    return done(f)


def pebbles():
    f = C.Frame(16, 16)
    for cx, cy, r in ((5, 10, 2.6), (10, 8, 2.2), (11, 12, 1.8)):
        blob(f, cx, cy, r, r * 0.8, STONE)
    return done(f)


def log(w=32, h=16):
    f = C.Frame(w, h)
    box(f, 4, 4, w - 6, h - 4, DARK_WOOD)
    for x in range(6, w - 7, 4):
        f.put(x, 7, DARK_WOOD[2])
        f.put(x + 2, 9, DARK_WOOD[0])
    blob(f, w - 5, h / 2, 2.6, 4, ((236, 200, 140), (214, 170, 110), (170, 126, 80)))
    f.put(w - 5, h // 2, (150, 104, 66))
    return done(f)


def wood_pile():
    f = C.Frame(32, 16)
    for oy, ox in ((9, 3), (9, 13), (4, 8)):
        box(f, ox, oy, ox + 14, oy + 4, DARK_WOOD)
        blob(f, ox + 14, oy + 2.5, 1.6, 2.5, ((236, 200, 140), (214, 170, 110), (170, 126, 80)))
    return done(f)


def stick():
    f = C.Frame(16, 16)
    f.line(3, 13, 13, 3, WOOD[1], 2)
    f.line(8, 8, 11, 9, WOOD[1])
    f.put(12, 9, LEAF[1])
    f.put(4, 13, WOOD[2])
    return done(f)


def rope():
    f = C.Frame(16, 16)
    for r, c in ((5.5, STRAW[2]), (4.5, STRAW[1]), (3.2, STRAW[0])):
        for k in range(40):
            a = k / 40 * math.tau
            f.put(8 + math.cos(a) * r, 8 + math.sin(a) * r * 0.8, c)
    f.line(12, 10, 14, 14, STRAW[1])
    return done(f)


def leather():
    f = C.Frame(16, 16)
    blob(f, 8, 8, 6, 5.5, ((214, 150, 96), (170, 108, 64), (118, 72, 46)))
    for p in ((2, 4), (13, 4), (2, 12), (13, 12)):
        f.put(*p, (170, 108, 64))
    f.line(5, 6, 10, 6, (214, 150, 96))
    return done(f)


def feather():
    f = C.Frame(16, 16)
    for k in range(10):
        x, y = 4 + k, 12 - k
        f.put(x, y, (250, 248, 240))
        f.put(x - 1, y - 1, (226, 230, 240) if k > 1 else (250, 248, 240))
        f.put(x + 1, y + 1, (190, 200, 220) if k > 1 else (250, 248, 240))
    f.line(2, 14, 5, 11, (160, 120, 90))
    return done(f)


def spore():
    f = C.Frame(16, 16)
    blob(f, 8, 9, 4.5, 4.5, ((236, 250, 170), (180, 220, 110), (110, 160, 80)))
    for p in ((3, 4), (12, 3), (13, 9), (4, 13)):
        f.put(*p, (236, 250, 170))
    f.put(7, 8, WHITE)
    return done(f)


def mushroom():
    f = C.Frame(16, 15)
    f.rect(6, 8, 9, 13, (244, 232, 206))
    f.rect(9, 8, 9, 13, (204, 182, 150))
    blob(f, 8, 7, 6.5, 4.2, ((240, 190, 130), (206, 140, 88), (150, 92, 62)))
    f.rect(2, 8, 14, 8, (150, 92, 62))
    for p in ((5, 5), (10, 4), (11, 7)):
        f.put(*p, (252, 240, 220))
    return done(f)


def fiber():
    f = C.Frame(5, 7)
    for x, top, c in ((0, 2, LEAF[0]), (2, 0, LEAF[1]), (4, 3, LEAF[2])):
        f.line(x, 6, x, top, c)
    f.put(1, 3, LEAF[1])
    f.put(3, 2, LEAF[0])
    return f


def ore(spot):
    f = C.Frame(16, 16)
    blob(f, 8, 9, 6, 5, ((120, 116, 132), (86, 82, 98), (58, 54, 70)))
    for x, y in ((5, 7), (9, 8), (7, 11), (11, 11), (10, 6)):
        f.put(x, y, spot[0])
        f.put(x + 1, y, spot[1])
    return done(f)


def coal():
    f = C.Frame(16, 16)
    blob(f, 8, 9, 5.5, 4.5, ((92, 90, 108), (48, 46, 60), (24, 22, 32)))
    f.put(6, 7, (150, 150, 170))
    return done(f)


def ingot(m):
    f = C.Frame(16, 16)
    for y in range(6, 12):
        inset = (11 - y) // 2
        for x in range(2 + inset, 14 - inset):
            f.put(x, y, m[0] if y < 8 else (m[1] if y < 10 else m[2]))
    f.line(4, 7, 9, 7, WHITE)
    return done(f)


def bandage():
    f = C.Frame(16, 16)
    blob(f, 7, 8, 5, 5, ((255, 252, 244), (236, 228, 214), (196, 184, 170)))
    for k in range(14):
        a = k / 14 * math.tau
        f.put(7 + math.cos(a) * 2.4, 8 + math.sin(a) * 2.4, (196, 184, 170))
    f.rect(11, 9, 14, 12, (236, 228, 214))
    f.line(12, 10, 13, 11, (226, 80, 80))
    return done(f)


def potion():
    f = C.Frame(16, 16)
    blob(f, 8, 10, 5, 4.5, ((255, 130, 140), (226, 60, 80), (150, 30, 56)))
    f.rect(6, 2, 9, 5, (210, 230, 240))
    f.rect(6, 1, 9, 2, (170, 120, 80))
    f.put(6, 8, WHITE)
    f.put(6, 9, (255, 200, 200))
    return done(f)


def bone():
    f = C.Frame(16, 16)
    f.line(4, 12, 11, 5, (244, 238, 220), 2)
    for cx, cy in ((3, 11), (5, 13), (11, 3), (13, 5)):
        blob(f, cx, cy, 1.6, 1.6, ((255, 252, 240), (236, 228, 206), (196, 186, 160)))
    return done(f)


def gel():
    f = C.Frame(16, 16)
    blob(f, 8, 10, 6, 4, ((170, 240, 130), (100, 200, 86), (52, 140, 70)))
    f.put(5, 8, WHITE)
    f.put(6, 8, WHITE)
    f.put(11, 6, (100, 200, 86))
    return done(f)


def gear_part():
    f = C.Frame(16, 16)
    m = MATERIALS["Iron"]
    for k in range(8):
        a = k / 8 * math.tau
        f.rect(int(8 + math.cos(a) * 5.5) - 1, int(8 + math.sin(a) * 5.5) - 1, int(8 + math.cos(a) * 5.5), int(8 + math.sin(a) * 5.5), m[1])
    blob(f, 8, 8, 4.8, 4.8, m)
    blob(f, 8, 8, 1.6, 1.6, (m[2], m[2], m[2]))
    return done(f)


def plot(wet):
    f = C.Frame(16, 16)
    soil = ((150, 104, 70), (116, 78, 54), (84, 56, 42)) if not wet else ((104, 74, 60), (80, 56, 48), (58, 40, 38))
    for y in range(16):
        for x in range(16):
            f.put(x, y, soil[1] if y % 4 not in (0, 3) else (soil[0] if y % 4 == 0 else soil[2]))
    if wet:
        for p in ((3, 5), (11, 9), (6, 13)):
            f.put(*p, (130, 150, 190))
    return f


def bench():
    f = C.Frame(32, 32)
    box(f, 3, 12, 28, 17, WOOD)
    f.rect(5, 18, 7, 28, WOOD[2])
    f.rect(24, 18, 26, 28, WOOD[2])
    f.rect(8, 22, 23, 23, WOOD[1])
    f.line(8, 8, 15, 11, STONE[1], 2)
    f.rect(17, 8, 20, 11, (176, 120, 70))
    f.rect(21, 9, 24, 11, (230, 220, 200))
    return done(f)


def furnace():
    f = C.Frame(32, 32)
    for y in range(6, 29):
        for x in range(5, 27):
            brick = ((x + (4 if (y // 4) % 2 else 0)) % 8 == 0) or y % 4 == 0
            f.put(x, y, STONE[2] if brick else (STONE[0] if x < 9 else STONE[1]))
    f.rect(11, 3, 20, 6, STONE[1])
    for y in range(15, 26):
        for x in range(10, 22):
            if (x - 16) ** 2 / 36 + (y - 26) ** 2 / 110 <= 1:
                f.put(x, y, (40, 24, 30))
    for x, y, c in ((14, 22, (255, 210, 90)), (16, 20, (255, 150, 60)), (18, 23, (255, 210, 90)), (15, 24, (250, 100, 50)), (17, 24, (250, 100, 50))):
        f.put(x, y, c)
    return done(f)


def anvil():
    f = C.Frame(32, 32)
    m = MATERIALS["Iron"]
    box(f, 6, 12, 25, 16, ((150, 156, 176), (96, 100, 122), (60, 62, 82)))
    for x in range(1, 6):
        f.put(x, 12 + (5 - x) // 2, (96, 100, 122))
        f.put(x, 13, (96, 100, 122))
    f.rect(12, 17, 19, 21, (72, 74, 96))
    box(f, 8, 22, 23, 25, ((150, 156, 176), (96, 100, 122), (60, 62, 82)))
    box(f, 4, 26, 27, 29, DARK_WOOD)
    f.line(7, 12, 24, 12, m[0])
    return done(f)


def tree_small():
    f = C.Frame(38, 34)
    f.rect(17, 20, 20, 33, DARK_WOOD[1])
    f.rect(20, 20, 20, 33, DARK_WOOD[2])
    blob(f, 19, 12, 14, 10, LEAF)
    blob(f, 12, 15, 6, 5, LEAF)
    blob(f, 26, 15, 6, 5, LEAF)
    return done(f)


def vehicle():
    f = C.Frame(99, 55)
    body = ((120, 200, 255), (60, 140, 230), (36, 86, 170))
    for y in range(18, 44):
        for x in range(6, 93):
            top = 18 if 26 <= x <= 72 else 30
            if y < top:
                continue
            f.put(x, y, body[0] if y < top + 3 else (body[1] if y < 38 else body[2]))
    for x0 in (30, 50):
        f.rect(x0, 21, x0 + 16, 28, (200, 236, 255))
        f.line(x0, 21, x0 + 4, 21, WHITE)
    f.rect(76, 32, 90, 35, (255, 240, 150))
    f.rect(6, 33, 10, 36, (255, 120, 100))
    for cx in (24, 74):
        blob(f, cx, 44, 7, 7, ((90, 90, 110), (50, 50, 66), (28, 28, 40)))
        blob(f, cx, 44, 3, 3, (STONE[0], STONE[1], STONE[1]))
    return done(f)


def house():
    f = C.Frame(128, 112)
    wall = ((246, 228, 196), (226, 202, 164), (186, 158, 120))
    roof = ((236, 110, 90), (196, 70, 62), (136, 44, 48))
    for y in range(52, 108):
        for x in range(16, 112):
            plank = y % 6 == 0
            f.put(x, y, wall[2] if plank else (wall[0] if x < 24 else wall[1]))
    for y in range(10, 56):
        half = (y - 10) * 1.35 + 6
        for x in range(int(64 - half), int(64 + half)):
            if 4 <= x < 124:
                row = (y - 10) // 5
                shade = roof[0] if x < 64 - half + 6 else (roof[2] if (x + row * 3) % 9 == 0 or y % 5 == 0 else roof[1])
                f.put(x, y, shade)
    f.rect(84, 14, 94, 34, STONE[1])
    f.rect(84, 14, 94, 16, STONE[0])
    f.rect(54, 76, 74, 107, DARK_WOOD[1])
    f.rect(54, 76, 56, 107, DARK_WOOD[0])
    f.put(70, 92, (255, 220, 100))
    for wx in (26, 84):
        f.rect(wx, 68, wx + 17, 83, DARK_WOOD[2])
        f.rect(wx + 2, 70, wx + 15, 81, (170, 220, 250))
        f.line(wx + 9, 70, wx + 9, 81, DARK_WOOD[2])
        f.line(wx + 2, 75, wx + 15, 75, DARK_WOOD[2])
        f.line(wx + 3, 71, wx + 6, 71, WHITE)
    f.rect(30, 84, 41, 86, LEAF[1])
    f.rect(88, 84, 99, 86, LEAF[1])
    return done(f)


def barricade():
    f = C.Frame(32, 18)
    f.rect(1, 11, 30, 13, DARK_WOOD[1])
    for x in range(3, 30, 6):
        f.line(x, 15, x + 3, 2, WOOD[1], 2)
        f.put(x + 3, 2, (244, 238, 220))
        f.put(x + 4, 1, (244, 238, 220))
    f.line(2, 8, 29, 8, (244, 238, 220))
    return done(f)


def arrow_tower():
    f = C.Frame(24, 32)
    for x in (4, 18):
        f.rect(x, 12, x + 1, 31, DARK_WOOD[1])
    f.line(5, 30, 18, 14, DARK_WOOD[2])
    f.line(5, 14, 18, 30, DARK_WOOD[2])
    box(f, 2, 8, 21, 12, WOOD)
    for y in range(1, 8):
        half = 11 - (8 - y) * 1.2
        f.line(12 - half, y, 12 + half, y, (196, 70, 62) if y > 2 else (236, 110, 90))
    f.put(12, 0, (236, 110, 90))
    return done(f)


def ballista():
    f = C.Frame(16, 16)
    box(f, 2, 10, 13, 12, DARK_WOOD)
    f.rect(4, 13, 5, 14, DARK_WOOD[2])
    f.rect(10, 13, 11, 14, DARK_WOOD[2])
    for k in range(14):
        a = math.radians(200 + k * 10.5)
        f.put(8 + math.cos(a) * 6, 9 + math.sin(a) * 5, WOOD[1])
    f.line(2, 7, 14, 7, (240, 236, 220))
    f.line(8, 2, 8, 10, STONE[1])
    f.put(8, 1, STONE[0])
    return done(f, keep=((240, 236, 220),))


def wood_wall():
    f = C.Frame(32, 32)
    for x in range(3, 29, 5):
        box(f, x, 6, x + 3, 30, WOOD)
        f.put(x + 1, 5, WOOD[1])
        f.put(x + 2, 5, WOOD[1])
        f.put(x + 1, 4, WOOD[0])
    f.rect(2, 12, 29, 13, DARK_WOOD[2])
    f.rect(2, 23, 29, 24, DARK_WOOD[2])
    return done(f)


def iron_wall():
    f = C.Frame(16, 32)
    m = MATERIALS["Iron"]
    for x in (3, 7, 11):
        f.rect(x, 5, x + 1, 30, m[1])
        f.put(x, 5, m[0])
        f.put(x, 3, m[0])
        f.put(x + 1, 4, m[1])
    for y in (9, 20):
        f.rect(1, y, 14, y + 1, m[2])
    return done(f)


def lantern():
    f = C.Frame(32, 48)
    f.rect(15, 14, 16, 46, (60, 62, 82))
    f.rect(11, 45, 20, 47, (60, 62, 82))
    f.rect(11, 4, 20, 14, (60, 62, 82))
    f.rect(12, 6, 19, 12, (255, 224, 120))
    f.rect(13, 7, 15, 9, (255, 250, 210))
    f.line(10, 3, 21, 3, (90, 92, 116))
    f.put(15, 1, (90, 92, 116))
    f.put(16, 2, (90, 92, 116))
    return done(f)


def palm():
    f = C.Frame(48, 48)
    for k in range(30):
        t = k / 29
        x = 20 + math.sin(t * 1.8) * 6
        f.put(x, 46 - k, WOOD[1] if k % 4 else WOOD[2])
        f.put(x + 1, 46 - k, WOOD[2])
    top = (27, 16)
    for a in (-2.8, -2.2, -1.3, -0.5, 0.1, 0.6):
        for k in range(15):
            x = top[0] + math.cos(a) * k
            y = top[1] + math.sin(a) * k + (k * k) * 0.05
            f.put(x, y, LEAF[1])
            f.put(x, y + 1, LEAF[2])
            f.put(x, y - 1, LEAF[0] if k % 3 else LEAF[1])
    for cx in (25, 29, 27):
        blob(f, cx, 19 + (cx == 27) * 2, 1.8, 1.8, ((170, 120, 80), (120, 80, 54), (80, 52, 40)))
    return done(f)


def snowman():
    f = C.Frame(16, 24)
    snow = ((255, 255, 255), (226, 236, 250), (180, 196, 226))
    blob(f, 8, 17, 6, 5.5, snow)
    blob(f, 8, 8, 4.2, 4, snow)
    f.put(6, 7, OUTLINE)
    f.put(9, 7, OUTLINE)
    f.put(8, 9, (250, 150, 60))
    f.put(9, 9, (250, 150, 60))
    f.rect(4, 11, 11, 12, (214, 60, 70))
    f.rect(5, 1, 10, 4, (60, 62, 82))
    f.rect(3, 4, 12, 4, (60, 62, 82))
    for y in (15, 18):
        f.put(8, y, OUTLINE)
    return done(f)


def spike_trap():
    f = C.Frame(16, 32)
    box(f, 1, 24, 14, 29, STONE)
    for x in (3, 7, 11):
        for k in range(6):
            f.put(x + (1 if k < 3 else 0), 23 - k, MATERIALS["Iron"][1 if k > 1 else 0])
            f.put(x + 1, 23 - k // 2, MATERIALS["Iron"][2])
    return done(f)


def web():
    f = C.Frame(16, 16)
    c = (236, 240, 250)
    for k in range(8):
        a = k / 8 * math.tau
        f.line(8, 8, 8 + math.cos(a) * 7, 8 + math.sin(a) * 7, c)
    for r in (2.5, 4.5, 6.5):
        for k in range(40):
            a = k / 40 * math.tau
            f.put(8 + math.cos(a) * r, 8 + math.sin(a) * r, c)
    return f


def fire_trap():
    f = C.Frame(16, 32)
    for x0 in (2, 6, 9):
        f.line(x0, 30, x0 + 5, 25, DARK_WOOD[1], 2)
    flame = ((255, 246, 170), (255, 190, 70), (236, 90, 50))
    for y in range(12, 27):
        t = (y - 12) / 14
        half = 1 + t * 5 - t * t * 2
        for x in range(int(8 - half), int(8 + half) + 1):
            d = abs(x + 0.5 - 8) / max(half, 0.5)
            f.put(x, y, flame[0] if d < 0.35 and t > 0.3 else (flame[1] if d < 0.7 else flame[2]))
    return done(f)


def flowers(color):
    f = C.Frame(16, 15)
    for x, top in ((4, 6), (8, 3), (12, 7)):
        f.line(x, 14, x, top + 1, LEAF[1])
        for dx, dy in ((0, -1), (-1, 0), (1, 0), (0, 1)):
            f.put(x + dx, top + dy, color)
        f.put(x, top, (255, 230, 120))
    return done(f)


def build(out):
    files = {}

    def save(path, frame):
        full = os.path.join(out, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        frame.image().save(full)
        files[path] = (frame.w, frame.h)

    for mi, (name, ramp) in enumerate(MATERIALS.items()):
        for piece, fn in GEAR.items():
            save(f"Gear/{name}/{piece}.png", fn(ramp))
    save("Gear/Arrow.png", icon_arrow())
    save("Gear/Watering_Can.png", icon_watering_can())
    items = {
        "grass": grass_tuft(False), "grass_mature": grass_tuft(True), "tree": tree_small(),
        "sapling": wheat(0), "rock": rock(), "log": log(), "bench": bench(),
        "seed": seed(), "wood": wood_pile(), "stone": pebbles(), "stick": stick(),
        "pebble": rock(), "rope": rope(), "leather": leather(), "feather": feather(),
        "spore": spore(), "mushroom": mushroom(), "fiber": fiber(), "coal": coal(),
        "copper_ore": ore(((255, 190, 130), (220, 120, 70))), "iron_ore": ore(((236, 214, 200), (190, 150, 130))),
        "gold_ore": ore(((255, 240, 140), (240, 190, 50))),
        "copper_ingot": ingot(MATERIALS["Copper"]), "iron_ingot": ingot(MATERIALS["Iron"]),
        "gold_ingot": ingot(MATERIALS["Gold"]), "bandage": bandage(), "potion": potion(),
        "bone": bone(), "slime_gel": gel(), "metal_part": gear_part(),
        "furnace": furnace(), "anvil": anvil(), "plot_tilled": plot(False), "plot_wet": plot(True),
        "crop_1": wheat(0), "crop_2": wheat(1), "crop_mature": wheat(2),
        "vehicle": vehicle(), "capital": house(), "barricade": barricade(),
        "arrow_tower": arrow_tower(), "ballista": ballista(), "wood_wall": wood_wall(),
        "iron_wall": iron_wall(), "lantern": lantern(), "palm": palm(), "snowman": snowman(),
        "spike_trap": spike_trap(), "web": web(), "fire_trap": fire_trap(),
        "flowers_pink": flowers((255, 150, 190)),
    }
    for k, fr in items.items():
        save(f"Items/{k}.png", fr)
    return files


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--dst", required=True)
    args = p.parse_args()
    files = build(args.dst)
    print(f"props ok: {len(files)} files")


if __name__ == "__main__":
    main()
