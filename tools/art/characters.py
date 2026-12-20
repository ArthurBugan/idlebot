import argparse
import math
import os

from PIL import Image

OUTLINE = (28, 10, 24)
INK = (10, 5, 20)
WHITE = (255, 255, 255)
SLASH = (214, 236, 255)

CAST = {
    "Alex": dict(
        skin=((249, 230, 207), (252, 186, 146)),
        hair=((255, 176, 92), (226, 110, 44), (150, 56, 34)),
        style="spiky",
        shirt=((92, 206, 190), (44, 150, 150), (28, 92, 104)),
        pants=((132, 98, 70), (96, 66, 50), (62, 40, 34)),
        shoes=((116, 72, 48), (70, 40, 32)),
        eyes=(40, 120, 110),
    ),
    "Josh": dict(
        skin=((255, 198, 139), (239, 123, 85)),
        hair=((84, 84, 112), (46, 44, 66), (24, 20, 36)),
        style="short",
        shirt=((236, 96, 82), (184, 52, 58), (120, 30, 46)),
        pants=((76, 96, 150), (52, 66, 112), (34, 40, 76)),
        shoes=((70, 70, 84), (40, 36, 52)),
        eyes=(60, 50, 90),
    ),
    "Lyria": dict(
        skin=((255, 213, 154), (244, 157, 104)),
        hair=((230, 222, 250), (176, 160, 222), (112, 92, 168)),
        style="long",
        shirt=((150, 214, 110), (92, 164, 76), (52, 108, 60)),
        pants=((236, 220, 180), (196, 170, 130), (140, 112, 86)),
        shoes=((150, 98, 70), (96, 58, 46)),
        eyes=(120, 70, 170),
    ),
    "Manu": dict(
        skin=((230, 142, 91), (187, 81, 56)),
        hair=((96, 66, 52), (58, 38, 34), (32, 20, 24)),
        style="curly",
        shirt=((250, 204, 84), (214, 150, 46), (154, 94, 34)),
        pants=((70, 120, 104), (46, 86, 80), (30, 56, 56)),
        shoes=((150, 76, 56), (96, 44, 40)),
        eyes=(70, 40, 30),
    ),
    "Tori": dict(
        skin=((249, 230, 207), (252, 186, 146)),
        hair=((255, 160, 196), (226, 96, 150), (150, 52, 110)),
        style="ponytail",
        shirt=((110, 150, 240), (70, 100, 200), (44, 60, 140)),
        pants=((244, 240, 228), (200, 192, 176), (140, 128, 120)),
        shoes=((92, 70, 130), (56, 40, 86)),
        eyes=(60, 90, 180),
    ),
}

TOOLS = {
    "sword": dict(handle=((132, 92, 56), 2), head=((228, 236, 246), (150, 162, 186), 7), guard=(232, 190, 80)),
    "axe": dict(handle=((150, 104, 62), 7), head=((206, 214, 228), (120, 128, 150), 0), kind="axe"),
    "pickaxe": dict(handle=((150, 104, 62), 7), head=((196, 204, 220), (112, 120, 142), 0), kind="pick"),
    "hoe": dict(handle=((150, 104, 62), 8), head=((180, 186, 200), (100, 106, 126), 0), kind="hoe"),
    "shovel": dict(handle=((150, 104, 62), 6), head=((196, 204, 220), (112, 120, 142), 0), kind="shovel"),
    "spear": dict(handle=((150, 104, 62), 13), head=((226, 232, 242), (130, 140, 160), 0), kind="spear"),
    "sickle": dict(handle=((150, 104, 62), 3), head=((222, 230, 240), (130, 140, 160), 0), kind="sickle"),
}


class Frame:
    def __init__(self, w=32, h=32):
        self.w, self.h = w, h
        self.px = {}

    def put(self, x, y, c):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[(x, y)] = c

    def has(self, x, y):
        return (x, y) in self.px

    def rect(self, x0, y0, x1, y1, c):
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.put(x, y, c)

    def line(self, x0, y0, x1, y1, c, thick=1):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        steps = int(math.ceil(n * 1.5))
        for i in range(steps + 1):
            t = i / steps
            x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            self.put(x, y, c)
            if thick > 1:
                self.put(x + 1, y, c)

    def outline(self, color=OUTLINE, keep=()):
        marks = []
        for y in range(self.h):
            for x in range(self.w):
                if (x, y) in self.px:
                    continue
                if any((x + dx, y + dy) in self.px and self.px[(x + dx, y + dy)] not in keep for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                    marks.append((x, y))
        for m in marks:
            self.px[m] = color

    def image(self):
        im = Image.new("RGBA", (self.w, self.h), (0, 0, 0, 0))
        for (x, y), c in self.px.items():
            im.putpixel((x, y), tuple(c) + ((255,) if len(c) == 3 else ()))
        return im


class Pose:
    def __init__(self, **kw):
        self.bob = 0
        self.lean = 0
        self.feet = (0, 0)
        self.lift = (0, 0)
        self.hand_far = None
        self.hand_near = None
        self.tool = None
        self.tool_angle = 0.0
        self.tool_behind = False
        self.arc = None
        self.bow = None
        self.arrow = None
        self.sit = False
        self.__dict__.update(kw)


HEAD_X, HEAD_Y, HEAD_W, HEAD_H = 10, 6, 12, 9


def head_mask(dx, dy):
    if dy < 0 or dy >= HEAD_H or dx < 0 or dx >= HEAD_W:
        return False
    if (dy == 0 or dy == HEAD_H - 1) and (dx < 2 or dx > HEAD_W - 3):
        return False
    if (dy == 1 or dy == HEAD_H - 2) and (dx < 1 or dx > HEAD_W - 2):
        return False
    return True


def draw_ears(f, ch, facing, ox, oy):
    sl, sd = ch["skin"]
    if facing == "side":
        for k in range(4):
            f.put(ox + 4 - k, oy + 3 + k // 2, sd if k > 1 else sl)
        return
    for side in (-1, 1):
        base = ox - 1 if side < 0 else ox + HEAD_W
        for k in range(4):
            f.put(base + side * k, oy + 4 - k // 2, sl if k < 2 else sd)
            if k < 3:
                f.put(base + side * k, oy + 5 - k // 2, sd)


def draw_head(f, ch, facing, ox, oy):
    sl, sd = ch["skin"]
    for dy in range(HEAD_H):
        for dx in range(HEAD_W):
            if not head_mask(dx, dy):
                continue
            shade = sd if (dy == HEAD_H - 1 or (dx >= HEAD_W - 2 and facing != "side") or (facing == "side" and dx <= 1)) else sl
            f.put(ox + dx, oy + dy, shade)
    if facing == "down":
        for ex in (3, 8):
            f.put(ox + ex, oy + 5, INK)
            f.put(ox + ex, oy + 6, ch["eyes"])
            f.put(ox + ex, oy + 4, INK)
        f.put(ox + 3, oy + 4, WHITE)
        f.put(ox + 8, oy + 4, WHITE)
        f.put(ox + 2, oy + 7, (250, 150, 150))
        f.put(ox + 9, oy + 7, (250, 150, 150))
        f.put(ox + 5, oy + 7, sd)
        f.put(ox + 6, oy + 7, sd)
    elif facing == "side":
        f.put(ox + 9, oy + 4, WHITE)
        f.put(ox + 9, oy + 5, INK)
        f.put(ox + 9, oy + 6, ch["eyes"])
        f.put(ox + 8, oy + 7, (250, 150, 150))
        f.put(ox + 11, oy + 6, sl)
        f.put(ox + 4, oy + 5, sd)
        f.put(ox + 4, oy + 6, sd)


def hair_tone(ch, x, y, cx, cy):
    hl, hm, hd = ch["hair"]
    v = (x - cx) * 0.5 + (y - cy) * 0.8
    if v < -3.2:
        return hl
    if v < 2.0:
        return hm
    return hd


def draw_hair(f, ch, facing, ox, oy, back_layer):
    style = ch["style"]
    cx, cy = ox + HEAD_W / 2 - 1, oy + 2
    pts = set()
    if style == "bandana":
        if back_layer:
            if facing != "down":
                tail_x = ox - 1 if facing == "side" else ox + 5
                for k in range(4):
                    f.put(tail_x - (k if facing == "side" else 0), oy + 2 + k, ch["hair"][1 if k % 2 else 2])
                    f.put(tail_x + (0 if facing == "side" else 1), oy + 2 + k, ch["hair"][2])
            return
        for dy in range(-1, 3):
            for dx in range(-1, HEAD_W + 1):
                if head_mask(max(0, min(HEAD_W - 1, dx)), dy) or (dy == -1 and 2 <= dx <= HEAD_W - 3):
                    f.put(ox + dx, oy + dy, ch["hair"][0] if dy < 1 and dx < 6 else (ch["hair"][1] if dy < 2 else ch["hair"][2]))
        if facing == "up":
            for dy in range(3, HEAD_H - 1):
                for dx in range(HEAD_W):
                    if head_mask(dx, dy):
                        f.put(ox + dx, oy + dy, ch["skin"][1] if dx > 7 else ch["skin"][0])
        return
    if back_layer:
        if style == "long":
            if facing in ("down", "up"):
                for y in range(oy + 4, oy + 15):
                    for x in range(ox - 1, ox + HEAD_W + 1):
                        if facing == "down" and ox + 1 <= x <= ox + HEAD_W - 2:
                            continue
                        pts.add((x, y))
                if facing == "up":
                    for y in range(oy + 8, oy + 15):
                        for x in range(ox, ox + HEAD_W):
                            pts.add((x, y))
            else:
                for y in range(oy + 3, oy + 15):
                    for x in range(ox - 1, ox + 4 - max(0, (y - oy - 11))):
                        pts.add((x, y))
        if style == "ponytail":
            if facing == "side":
                for i, (x, y) in enumerate([(ox - 1, oy + 2), (ox - 2, oy + 3), (ox - 3, oy + 4), (ox - 3, oy + 5), (ox - 3, oy + 6), (ox - 2, oy + 7), (ox - 2, oy + 8), (ox - 3, oy + 9)]):
                    pts.add((x, y))
                    pts.add((x + 1, y))
            elif facing == "up":
                for y in range(oy + 3, oy + 12):
                    for x in range(ox + 5, ox + 7 + (1 if 5 < y - oy < 10 else 0)):
                        pts.add((x, y))
            else:
                for y in range(oy + 1, oy + 6):
                    pts.add((ox + HEAD_W, y))
                    pts.add((ox + HEAD_W + 1, y + 1))
        for x, y in pts:
            f.put(x, y, hair_tone(ch, x, y, cx, cy + 4))
        return
    def fringe(dx):
        if style == "spiky":
            return 3 + (1 if dx % 3 == 1 else 0)
        if style == "short":
            return 2 + (1 if dx in (3, 4, 5) else 0)
        if style == "curly":
            return 3 + (dx % 2)
        if style == "long":
            return 3 if dx in (5, 6) else 2 + (1 if dx < 5 else 0) + (dx > 8)
        return 3 + (1 if dx in (2, 3, 8) else 0)
    for dy in range(-1, HEAD_H):
        for dx in range(-1, HEAD_W + 1):
            inside = head_mask(dx, dy) or head_mask(dx, dy + 1) and dy == -1 or (dx in (-1, HEAD_W) and 1 <= dy <= 6 and head_mask(max(0, min(HEAD_W - 1, dx)), dy))
            if not inside:
                continue
            if facing == "up":
                if dy > HEAD_H - 2 and style in ("short", "spiky"):
                    continue
                pts.add((ox + dx, oy + dy))
            elif facing == "down":
                side = dx <= 0 or dx >= HEAD_W - 1
                depth = fringe(dx)
                if dy < depth or (side and dy < (8 if style in ("long", "curly") else 6)):
                    pts.add((ox + dx, oy + dy))
            else:
                depth = fringe(dx)
                back = dx <= 5 - (1 if style == "short" else 0)
                if dy < depth - (1 if dx > 8 else 0) or (back and dy < 7 + (1 if style in ("long", "curly") else 0)):
                    pts.add((ox + dx, oy + dy))
    if style == "spiky":
        for sx, sy in [(1, -2), (3, -3), (4, -2), (6, -3), (7, -2), (9, -3), (10, -2)]:
            for k in range(-sy - 1):
                pts.add((ox + sx, oy - 1 - k))
        pts.add((ox + HEAD_W, oy + 1))
        pts.add((ox - 1, oy + 1))
    if style == "curly":
        for sx in range(0, HEAD_W, 3):
            for ex in (0, 1):
                pts.add((ox + sx + ex, oy - 2))
        for sy in range(0, 8 if facing != "down" else 7, 3):
            for ey in (0, 1):
                pts.add((ox - 2, oy + sy + ey))
                pts.add((ox + HEAD_W + 1, oy + sy + ey))
    if style == "ponytail" and facing != "up":
        pts.add((ox + 4, oy - 2))
        pts.add((ox + 5, oy - 2))
        pts.add((ox + 6, oy - 2))
    for x, y in pts:
        f.put(x, y, hair_tone(ch, x, y, cx, cy))
    if facing == "down":
        for dx in range(1, HEAD_W - 1):
            y = oy + fringe(dx) - 1
            if (ox + dx, y) in pts and dx % 2 == 0:
                f.put(ox + dx, y, ch["hair"][2])
    hl = ch["hair"][0]
    for x, y in [(ox + 3, oy + 0), (ox + 4, oy + 0), (ox + 2, oy + 1)]:
        if (x, y) in pts:
            f.put(x, y, hl if facing != "up" else ch["hair"][1])


def draw_legs(f, ch, facing, pose, bx, by):
    pl, pm, pd = ch["pants"]
    sl, sd = ch["shoes"]
    if pose.sit:
        if facing == "side":
            f.rect(bx + 4, by + 6, bx + 7, by + 7, pm)
            f.rect(bx + 6, by + 8, bx + 7, by + 9, pm)
            f.rect(bx + 6, by + 10, bx + 8, by + 10, sl)
        else:
            f.rect(bx + 1, by + 6, bx + 3, by + 9, pm)
            f.rect(bx + 6, by + 6, bx + 8, by + 9, pd)
            f.rect(bx + 1, by + 10, bx + 3, by + 10, sl)
            f.rect(bx + 6, by + 10, bx + 8, by + 10, sl)
        return
    if facing in ("down", "up"):
        f.rect(bx + 1, by + 6, bx + 8, by + 6, pm)
        for i, lx in enumerate((bx + 1, bx + 5)):
            lift = pose.lift[i]
            col = pm if i == 0 else pd
            if facing == "up":
                col = pd if i == 0 else pm
            f.rect(lx, by + 7, lx + 2, by + 8 - lift, col)
            f.put(lx, by + 7, pl if i == 0 else col)
            f.rect(lx, by + 9 - lift, lx + 2 + (1 if i == 1 else 0) - (1 if i == 1 else 0), by + 10 - lift, sl)
            f.put(lx + (2 if i == 1 else 0), by + 10 - lift, sd)
        f.put(bx + 4, by + 7, pd)
    else:
        for i in (0, 1):
            off = pose.feet[i]
            lift = pose.lift[i]
            col = pd if i == 0 else pm
            hip = (bx + 3, by + 6)
            foot = (bx + 3 + off, by + 9 - lift)
            f.line(hip[0], hip[1], foot[0], foot[1], col, thick=2)
            f.rect(foot[0], foot[1], foot[0] + 2, foot[1] + 1, sd if i == 0 else sl)
            f.put(foot[0] + 3, foot[1] + 1, sd if i == 0 else sl)


def draw_torso(f, ch, facing, pose, bx, by):
    cl, cm, cd = ch["shirt"]
    pl, pm, pd = ch["pants"]
    if facing in ("down", "up"):
        f.rect(bx + 1, by, bx + 8, by + 4, cm)
        f.rect(bx + 1, by, bx + 2, by + 3, cl)
        f.rect(bx + 7, by, bx + 8, by + 4, cd)
        f.rect(bx + 1, by + 4, bx + 8, by + 4, cd)
        f.rect(bx + 1, by + 5, bx + 8, by + 5, pd)
        if facing == "down":
            f.put(bx + 4, by, ch["skin"][1])
            f.put(bx + 5, by, ch["skin"][1])
            f.put(bx + 4, by + 1, cd)
            f.put(bx + 5, by + 5, (226, 196, 110))
        else:
            f.rect(bx + 4, by + 1, bx + 4, by + 3, cd)
    else:
        f.rect(bx + 1, by, bx + 6, by + 4, cm)
        f.rect(bx + 5, by, bx + 6, by + 3, cl)
        f.rect(bx + 1, by, bx + 2, by + 4, cd)
        f.rect(bx + 1, by + 5, bx + 6, by + 5, pd)
        f.put(bx + 6, by + 5, (226, 196, 110))


def draw_arm(f, ch, shoulder, hand, sleeve, skin):
    f.line(shoulder[0], shoulder[1], (shoulder[0] * 0.45 + hand[0] * 0.55), (shoulder[1] * 0.45 + hand[1] * 0.55), sleeve, thick=2)
    f.line((shoulder[0] * 0.45 + hand[0] * 0.55), (shoulder[1] * 0.45 + hand[1] * 0.55), hand[0], hand[1], skin, thick=1)
    f.rect(int(round(hand[0])), int(round(hand[1])), int(round(hand[0])) + 1, int(round(hand[1])) + 1, skin)


def tool_points(hand, angle, length):
    ca, sa = math.cos(angle), math.sin(angle)
    return [(hand[0] + ca * i, hand[1] + sa * i) for i in range(length)]


def draw_tool(f, name, hand, angle):
    t = TOOLS[name]
    hcol, hlen = t["handle"]
    hl, hd, blade = t["head"]
    ca, sa = math.cos(angle), math.sin(angle)
    px, py = -sa, ca
    if name == "sword":
        for i in range(-1, hlen):
            f.put(hand[0] + ca * i, hand[1] + sa * i, hcol)
        gx, gy = hand[0] + ca * hlen, hand[1] + sa * hlen
        for k in (-2, -1, 0, 1, 2):
            f.put(gx + px * k, gy + py * k, t["guard"])
        for i in range(1, blade + 1):
            bx, by = gx + ca * i, gy + sa * i
            f.put(bx, by, hl)
            f.put(bx + px, by + py, hd)
        f.put(gx + ca * (blade + 1), gy + sa * (blade + 1), hl)
        return
    for i in range(-2, hlen):
        f.put(hand[0] + ca * i, hand[1] + sa * i, hcol)
    tx, ty = hand[0] + ca * (hlen - 1), hand[1] + sa * (hlen - 1)
    kind = t["kind"]
    if kind == "axe":
        for k in range(0, 4):
            for j in (-1, 0, 1):
                f.put(tx + px * k + ca * j, ty + py * k + sa * j, hl if k < 3 else hd)
        f.put(tx - px, ty - py, hd)
    elif kind == "pick":
        for k in range(-4, 5):
            bend = abs(k) * 0.35
            f.put(tx + px * k - ca * bend, ty + py * k - sa * bend, hl if k < 0 else hd)
    elif kind == "hoe":
        for k in range(0, 4):
            f.put(tx + px * k, ty + py * k, hl)
            f.put(tx + px * k - ca, ty + py * k - sa, hd)
    elif kind == "shovel":
        for i in range(0, 4):
            for k in (-1, 0, 1):
                f.put(tx + ca * i + px * k, ty + sa * i + py * k, hl if k < 1 else hd)
    elif kind == "spear":
        for i in range(0, 4):
            w = 1 if i < 2 else 0
            for k in range(-w, w + 1):
                f.put(tx + ca * i + px * k, ty + sa * i + py * k, hl if k <= 0 else hd)
        f.put(tx - ca, ty - sa, (200, 60, 60))
    elif kind == "sickle":
        for k in range(0, 7):
            a = angle - 1.3 + k * 0.38
            f.put(tx + math.cos(a) * 3.5 + ca * 1.5, ty + math.sin(a) * 3.5 + sa * 1.5, hl if k < 4 else hd)


def draw_arc(f, center, radius, a0, a1, fade=False):
    steps = 24
    for i in range(steps + 1):
        a = a0 + (a1 - a0) * i / steps
        t = i / steps
        x, y = center[0] + math.cos(a) * radius, center[1] + math.sin(a) * radius
        if fade and i % 3:
            continue
        f.put(x, y, WHITE if t > 0.35 else SLASH)
        if not fade and t > 0.5:
            f.put(center[0] + math.cos(a) * (radius - 1), center[1] + math.sin(a) * (radius - 1), SLASH)


def draw_bow(f, hand, facing, draw):
    wood, string = (150, 96, 56), (236, 230, 214)
    if facing == "side":
        x, y = hand
        pts = [(x + 2, y - 5), (x + 3, y - 4), (x + 3, y - 3), (x + 4, y - 2), (x + 4, y - 1), (x + 4, y), (x + 4, y + 1), (x + 3, y + 2), (x + 3, y + 3), (x + 2, y + 4)]
        for p in pts:
            f.put(p[0], p[1], wood)
        sx = x + 2 - draw
        f.line(x + 2, y - 5, sx, y - 1, string)
        f.line(sx, y - 1, x + 2, y + 4, string)
        return sx
    x, y = hand
    for k in range(-5, 6):
        f.put(x + k, y - 2 + abs(k) * 0.3, wood)
    f.line(x - 5, y - 1, x + 5, y - 1, string)
    return x


def body_origin(pose):
    return 11, 15 + pose.bob


def render(ch, facing, pose, w=32, h=32, base_y=0):
    f = Frame(w, h)
    bx, by = body_origin(pose)
    by += base_y
    hx, hy = HEAD_X + pose.lean, HEAD_Y + pose.bob + base_y
    if facing == "side":
        bx += 1
        hx -= 0
    sleeve = ch["shirt"][1]
    sleeve_dark = ch["shirt"][2]
    skin = ch["skin"][0]
    skin_dark = ch["skin"][1]
    if facing == "down":
        sh_far, sh_near = (bx + 9, by + 1), (bx, by + 1)
    elif facing == "up":
        sh_far, sh_near = (bx, by + 1), (bx + 9, by + 1)
    else:
        sh_far, sh_near = (bx + 4, by + 1), (bx + 3, by + 1)
    hand_far = pose.hand_far or (sh_far[0] + (0 if facing == "side" else 0), sh_far[1] + 3)
    hand_near = pose.hand_near or (sh_near[0], sh_near[1] + 3)
    hand_far = (hand_far[0], hand_far[1] + 0)
    draw_hair(f, ch, facing, hx, hy, back_layer=True)
    if pose.tool and (pose.tool_behind or facing == "up"):
        draw_tool(f, pose.tool, hand_near, pose.tool_angle)
    if facing == "side" or facing == "up":
        draw_arm(f, ch, sh_far, hand_far, sleeve_dark, skin_dark)
    draw_legs(f, ch, facing, pose, bx, by)
    draw_torso(f, ch, facing, pose, bx, by)
    if facing == "down":
        draw_arm(f, ch, sh_far, hand_far, sleeve_dark, skin_dark)
    if ch.get("ears"):
        draw_ears(f, ch, facing, hx, hy)
    draw_head(f, ch, facing, hx, hy)
    draw_hair(f, ch, facing, hx, hy, back_layer=False)
    if facing == "up" and pose.tool:
        pass
    draw_arm(f, ch, sh_near, hand_near, sleeve, skin)
    if pose.bow is not None:
        sx = draw_bow(f, hand_near, facing, pose.bow)
    if pose.tool and not (pose.tool_behind or facing == "up"):
        draw_tool(f, pose.tool, hand_near, pose.tool_angle)
    f.outline(OUTLINE)
    if pose.arrow is not None:
        ax, ay = pose.arrow
        if facing == "side":
            f.line(ax, ay, ax + 6, ay, (200, 170, 120))
            f.put(ax + 7, ay, (214, 220, 232))
            f.put(ax, ay - 1, (240, 240, 240))
        else:
            f.line(ax, ay, ax, ay - 6, (200, 170, 120))
            f.put(ax, ay - 7, (214, 220, 232))
    if pose.arc:
        draw_arc(f, *pose.arc)
    return f


def shoulder_of(facing, pose):
    bx, by = body_origin(pose)
    if facing == "side":
        return (bx + 4, by + 1)
    if facing == "down":
        return (bx, by + 1)
    return (bx + 9, by + 1)


def polar(c, r, a):
    return (c[0] + math.cos(a) * r, c[1] + math.sin(a) * r)


def idle(facing, i):
    bob = [0, 0, 1, 1][i]
    return Pose(bob=bob)


def walk(facing, i, run=False):
    n = 8 if run else 6
    ph = i / n * math.tau
    s = math.sin(ph)
    amp = 3 if run else 2
    bob = 1 if abs(s) > 0.7 else 0
    if run:
        bob = [0, 1, 1, 0, 0, 1, 1, 0][i]
    lean = 1 if (run and facing == "side") else 0
    if facing == "side":
        feet = (int(round(s * amp)), int(round(-s * amp)))
        lift = (1 if s < -0.3 else 0, 1 if s > 0.3 else 0)
        p = Pose(bob=bob, feet=feet, lift=lift, lean=lean)
        sh = shoulder_of(facing, p)
        p.hand_near = (sh[0] - s * amp, sh[1] + 3)
        p.hand_far = (sh[0] + s * amp, sh[1] + 3)
        return p
    lift = (1 if s > 0.3 else 0, 1 if s < -0.3 else 0)
    p = Pose(bob=bob, lift=lift)
    sh = shoulder_of(facing, p)
    other = (sh[0] + 9, sh[1]) if facing == "down" else (sh[0] - 9, sh[1])
    p.hand_near = (sh[0] - 0.4, sh[1] + 3 + (1 if s > 0.3 else 0))
    p.hand_far = (other[0], other[1] + 3 + (1 if s < -0.3 else 0))
    return p


def swing_pose(facing, angles, i, tool, arcs, reach=4):
    a = angles[i]
    p = Pose(tool=tool)
    sh = shoulder_of(facing, p)
    if facing == "side":
        p.hand_near = polar(sh, reach, a)
        p.tool_angle = a
    elif facing == "down":
        p.hand_near = polar(sh, reach, a)
        p.tool_angle = a
    else:
        p.hand_near = polar(sh, reach, a)
        p.tool_angle = a
        p.tool_behind = True
    arc = arcs.get(i)
    if arc:
        p.arc = (sh, arc[0], arc[1], arc[2], arc[3] if len(arc) > 3 else False)
    return p


def flip_angle(a):
    return math.pi - a


def sword(facing, i):
    if facing == "side":
        ang = [-2.4, -2.6, -1.4, 0.2, 0.9, 1.2, -2.2, -2.5, 0.6, 1.4]
        arcs = {2: (10, -2.2, 0.4), 3: (10, -1.8, 1.0), 4: (10, -0.6, 1.2, True), 7: (9, -2.4, -1.4), 8: (9, -1.8, 1.2), 9: (9, 0.2, 1.4, True)}
    elif facing == "down":
        ang = [-2.6, -2.8, -1.6, 0.6, 1.6, 2.2, -0.6, -0.4, 1.4, 2.4]
        arcs = {2: (10, -2.8, -0.8), 3: (10, -2.2, 1.2), 4: (10, -0.4, 2.0, True), 7: (9, -0.8, 1.2), 8: (9, 0.0, 2.6), 9: (9, 1.6, 2.8, True)}
    else:
        ang = [-0.6, -0.4, -1.6, -2.6, -3.0, -3.3, -2.4, -2.6, -1.0, -0.2]
        arcs = {2: (10, -0.4, -2.2), 3: (10, -0.8, -3.0), 4: (10, -2.2, -3.4, True), 7: (9, -2.6, -1.4), 8: (9, -2.0, -0.2), 9: (9, -1.0, 0.2, True)}
    p = swing_pose(facing, ang, i, "sword", {k: (v[0], v[1], v[2], v[3] if len(v) > 3 else False) for k, v in arcs.items()})
    p.bob = 1 if i in (4, 9) else 0
    return p


def chop(facing, i, tool, n=6, arc=True):
    if facing == "side":
        ang = [-2.2, -2.6, -1.6, -0.2, 0.7, 0.4]
        arcs = {2: (9, -2.4, -0.8), 3: (9, -2.0, 0.4)} if arc else {}
    elif facing == "down":
        ang = [-1.9, -2.2, -1.4, 0.6, 1.4, 1.2]
        arcs = {2: (9, -2.2, -0.6), 3: (9, -1.8, 1.0)} if arc else {}
    else:
        ang = [-1.2, -1.0, -1.5, -2.0, -2.3, -2.2]
        arcs = {}
    if n == 5:
        ang = ang[:2] + ang[3:]
        arcs = {k - (1 if k > 2 else 0): v for k, v in arcs.items() if k != 2}
    p = swing_pose(facing, ang, i, tool, {k: (v[0], v[1], v[2], False) for k, v in arcs.items()})
    p.bob = 1 if i == n - 2 else 0
    return p


def sickle(facing, i):
    if facing == "side":
        ang = [-0.9, -1.2, -0.4, 0.4, 1.0, 0.6]
        arcs = {2: (8, -1.2, 0.6), 3: (8, -0.6, 1.2, True)}
    elif facing == "down":
        ang = [-2.6, -2.9, -1.8, 0.2, 1.0, 0.6]
        arcs = {2: (8, -3.0, -0.4), 3: (8, -1.6, 1.2, True)}
    else:
        ang = [-0.4, -0.2, -1.2, -2.4, -2.9, -2.6]
        arcs = {}
    return swing_pose(facing, ang, i, "sickle", {k: (v[0], v[1], v[2], v[3] if len(v) > 3 else False) for k, v in arcs.items()})


def bow(facing, i):
    draws = [0, 1, 2, 3, 3, 0, 0]
    p = Pose(bow=draws[i])
    sh = shoulder_of(facing, p)
    if facing == "side":
        p.hand_near = (sh[0] + 4, sh[1] + 1)
        p.hand_far = (sh[0] + 3 - draws[i], sh[1] + 1)
        if 2 <= i <= 4:
            p.arrow = (sh[0] + 3 - draws[i], sh[1] + 1)
        if i == 5:
            p.arrow = (sh[0] + 12, sh[1] + 1)
        if i == 6:
            p.arrow = None
    elif facing == "down":
        p.hand_near = (sh[0] + 4, sh[1] + 5)
        p.hand_far = (sh[0] + 6, sh[1] + 4 - draws[i])
        if 2 <= i <= 4:
            p.arrow = (sh[0] + 4, sh[1] + 9 + draws[i])
    else:
        p.hand_near = (sh[0] - 4, sh[1] - 2)
        p.hand_far = (sh[0] - 6, sh[1] + draws[i] - 1)
        if 2 <= i <= 4:
            p.arrow = (sh[0] - 4, sh[1] - 2)
        if i == 5:
            p.arrow = (sh[0] - 4, sh[1] - 9)
    return p


def punch(facing, i):
    ext = [0, 1, 4, 5, 1][i]
    p = Pose(bob=1 if i == 3 else 0)
    sh = shoulder_of(facing, p)
    if facing == "side":
        p.hand_near = (sh[0] + 1 + ext, sh[1] + 2)
        p.hand_far = (sh[0] - 1, sh[1] + 3)
        if i == 3:
            p.arc = ((sh[0] + ext + 3, sh[1] + 2), 3, -1.0, 1.0, False)
    elif facing == "down":
        p.hand_near = (sh[0] + 2, sh[1] + 3 + ext)
        if i == 3:
            p.arc = ((sh[0] + 3, sh[1] + 9), 3, 0.4, 2.6, False)
    else:
        p.hand_near = (sh[0] - 2, sh[1] + 1 - ext)
    return p


SHEETS = [
    ("Idle", 4, idle),
    ("Walk", 6, walk),
    ("Run", 8, lambda d, i: walk(d, i, True)),
    ("Sword", 10, sword),
    ("Bow_and_Arrow", 7, bow),
    ("Axe", 6, lambda d, i: chop(d, i, "axe")),
    ("Sickle", 6, sickle),
    ("Pickaxe", 6, lambda d, i: chop(d, i, "pickaxe", arc=False)),
    ("Hoe", 6, lambda d, i: chop(d, i, "hoe", arc=False)),
    ("Shovel", 5, lambda d, i: chop(d, i, "shovel", 5, arc=False)),
    ("Throwing_items", 5, punch),
]

DIRS = ["down", "up", "side"]

HORSE = dict(body=((176, 120, 76), (138, 88, 56), (92, 56, 40)), mane=((70, 46, 40), (40, 24, 26)), hoof=(52, 40, 40), saddle=((170, 52, 52), (112, 30, 40)))


def draw_horse(f, facing, phase, run, ground=45):
    bl, bm, bd = HORSE["body"]
    ml, md = HORSE["mane"]
    hoof = HORSE["hoof"]
    sl, sd = HORSE["saddle"]
    bounce = int(round(abs(math.sin(phase)) * (2 if run else 0)))
    if facing == "side":
        top = ground - 14 - bounce
        for i, (lx, ph) in enumerate([(9, 0), (11, math.pi), (21, math.pi * 0.5), (23, math.pi * 1.5)]):
            sw = math.sin(phase + ph) * (3 if run else 0.4)
            col = bd if i % 2 == 0 else bm
            hipx, hipy = lx, top + 7
            fx, fy = lx + sw, ground - (1 if run and math.cos(phase + ph) > 0.4 else 0)
            f.line(hipx, hipy, fx, fy - 1, col, thick=2)
            f.rect(int(round(fx)), int(round(fy)) - 1, int(round(fx)) + 1, int(round(fy)), hoof)
        for y in range(top, top + 9):
            for x in range(6, 27):
                dx, dy = (x - 15.5) / 10.0, (y - top - 4.5) / (4.6 + max(0.0, (x - 15.5) / 10.0) * 0.8)
                if dx * dx + dy * dy <= 1.0:
                    f.put(x, y, bl if dy < -0.3 else (bm if dy < 0.5 else bd))
        for k in range(9):
            x0 = 19 + k * 0.7
            f.rect(int(x0), top + 3 - k, int(x0 + 4.5), top + 3 - k, bm if k > 1 else bl)
            f.put(int(x0) + 4, top + 3 - k, bd)
        rows = [(26, 28, -9), (25, 29, -8), (25, 30, -7), (26, 31, -6), (27, 31, -5), (28, 31, -4)]
        for x0, x1, dy in rows:
            f.rect(x0, top + dy, x1, top + dy, bm if dy < -5 else bl)
        f.rect(29, top - 5, 31, top - 4, bl)
        f.put(30, top - 4, bd)
        f.put(27, top - 8, INK)
        f.put(25, top - 10, bm)
        f.put(25, top - 11, bd)
        f.put(27, top - 10, bd)
        for k in range(10):
            x0 = 19 + k * 0.7
            f.put(int(x0) - 1, top + 3 - k, ml if k % 2 else md)
            f.put(int(x0), top + 3 - k, md if k % 3 == 0 else ml)
        f.put(25, top - 9, ml)
        f.put(24, top - 8, md)
        tail_sw = int(round(math.sin(phase) * 1.5))
        for k in range(8):
            f.put(5 - k // 3, top + 1 + k + (tail_sw if k > 4 else 0), md if k % 2 else ml)
        f.rect(13, top - 1, 19, top + 1, sl)
        f.rect(13, top + 2, 19, top + 2, sd)
        return (16, top - 1)
    top = ground - 18 - bounce
    for i, lx in enumerate((11, 14, 17, 20)):
        lift = 1 if run and (i + int(phase / math.pi * 2)) % 2 else 0
        f.rect(lx, top + 11, lx + 1, ground - 1 - lift, bd if i in (0, 3) else bm)
        f.rect(lx, ground - lift - 1, lx + 1, ground - lift, hoof)
    for y in range(top, top + 13):
        for x in range(9, 24):
            dx, dy = (x - 16) / 6.8, (y - top - 6) / 6.5
            if dx * dx + dy * dy <= 1.0:
                f.put(x, y, bl if dx < -0.45 else (bm if dx < 0.45 else bd))
    if facing == "down":
        f.rect(13, top + 4, 19, top + 14, bm)
        f.rect(14, top + 13, 18, top + 16, bl)
        f.rect(13, top + 4, 13, top + 13, bl)
        f.put(14, top + 9, INK)
        f.put(18, top + 9, INK)
        f.put(15, top + 15, bd)
        f.put(17, top + 15, bd)
        f.rect(15, top + 1, 17, top + 5, ml)
        f.rect(12, top + 2, 12, top + 3, bd)
        f.rect(20, top + 2, 20, top + 3, bd)
    else:
        tail_sw = int(round(math.sin(phase) * 1.5))
        for k in range(8):
            f.rect(15 + tail_sw * (k > 3), top + 8 + k, 17 + tail_sw * (k > 3), top + 8 + k, md if k % 2 else ml)
        f.rect(14, top - 3, 18, top, bm)
        f.rect(15, top - 3, 17, top, ml)
    f.rect(11, top + 1, 21, top + 3, sl)
    f.rect(11, top + 4, 21, top + 4, sd)
    return (16, top)


def render_horse(ch, facing, phase, run):
    f = Frame(32, 48)
    saddle = draw_horse(f, facing, phase, run)
    rider = render(ch, facing, Pose(sit=True), w=32, h=48, base_y=0)
    dy = saddle[1] - 21 - 2 + (5 if facing != "side" else 0)
    dx = saddle[0] - 16
    for (x, y), c in rider.px.items():
        if c == OUTLINE and (x, y + dy) in f.px:
            continue
        nx, ny = x + dx, y + dy
        if 0 <= nx < 32 and 0 <= ny < 48:
            f.px[(nx, ny)] = c
    if facing == "down":
        front = Frame(32, 48)
        draw_horse(front, facing, phase, run)
        for (x, y), c in front.px.items():
            if 13 <= x <= 19 and y >= saddle[1] + 4:
                f.px[(x, y)] = c
    out = Frame(32, 48)
    out.px = dict(f.px)
    out.outline(OUTLINE)
    return out


def build_character(name, ch, out_dir):
    os.makedirs(os.path.join(out_dir, "Horse"), exist_ok=True)
    for sheet, n, fn in SHEETS:
        im = Image.new("RGBA", (32 * n, 96), (0, 0, 0, 0))
        for r, facing in enumerate(DIRS):
            for i in range(n):
                fr = render(ch, facing, fn(facing, i))
                im.alpha_composite(fr.image(), (i * 32, r * 32))
        im.save(os.path.join(out_dir, sheet + ".png"))
    idle_im = Image.new("RGBA", (192, 48), (0, 0, 0, 0))
    for g, facing in enumerate(DIRS):
        for k in range(2):
            fr = render_horse(ch, facing, k * math.pi / 2, False)
            idle_im.alpha_composite(fr.image(), ((g * 2 + k) * 32, 0))
    idle_im.save(os.path.join(out_dir, "Horse", "Horse_idle.png"))
    run_im = Image.new("RGBA", (192, 144), (0, 0, 0, 0))
    for r, facing in enumerate(DIRS):
        for k in range(6):
            fr = render_horse(ch, facing, k / 6 * math.tau, True)
            run_im.alpha_composite(fr.image(), (k * 32, r * 48))
    run_im.save(os.path.join(out_dir, "Horse", "Horse_run.png"))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--dst", required=True)
    p.add_argument("--only")
    args = p.parse_args()
    for name, ch in CAST.items():
        if args.only and name != args.only:
            continue
        build_character(name, ch, os.path.join(args.dst, name))
    print("characters", len(CAST))


if __name__ == "__main__":
    main()
