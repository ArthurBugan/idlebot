import argparse
import math
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import characters as C

OUTLINE = C.OUTLINE
WHITE = (255, 255, 255)

ROWS = ["down", "up", "right", "left"]

SLIMES = {
    "Green": ((168, 236, 120), (98, 196, 82), (52, 140, 66), (30, 84, 54)),
    "Blue": ((150, 220, 255), (80, 166, 236), (44, 108, 196), (30, 56, 130)),
    "Pink": ((255, 196, 220), (240, 130, 176), (196, 78, 136), (124, 44, 96)),
    "Pupple": ((214, 170, 255), (164, 110, 230), (114, 66, 186), (70, 36, 124)),
    "Black": ((120, 116, 150), (76, 72, 104), (46, 42, 70), (24, 20, 40)),
    "Golden": ((255, 240, 150), (250, 200, 70), (210, 140, 30), (140, 80, 20)),
}

MYCONIDS = {
    "Green": ((150, 220, 110), (96, 176, 76), (54, 120, 60)),
    "Blue": ((130, 190, 255), (76, 132, 230), (44, 78, 170)),
    "Pink": ((255, 170, 210), (232, 104, 160), (166, 58, 116)),
    "Purple": ((200, 150, 250), (150, 96, 214), (96, 56, 160)),
    "Red": ((250, 120, 100), (214, 60, 56), (140, 30, 44)),
}

GOBLIN = dict(
    skin=((150, 200, 90), (96, 150, 64)),
    hair=((214, 74, 60), (168, 44, 44), (110, 28, 36)),
    style="bandana",
    ears=True,
    shirt=((176, 140, 96), (134, 100, 66), (90, 64, 46)),
    pants=((110, 90, 70), (80, 62, 50), (54, 40, 36)),
    shoes=((84, 60, 44), (52, 36, 30)),
    eyes=(236, 60, 40),
)


def mirror(fr):
    out = C.Frame(fr.w, fr.h)
    out.px = {(fr.w - 1 - x, y): c for (x, y), c in fr.px.items()}
    return out


def flash(fr, amount):
    out = C.Frame(fr.w, fr.h)
    for k, c in fr.px.items():
        out.px[k] = tuple(int(v + (255 - v) * amount) for v in c[:3])
    return out


def shift(fr, dx, dy):
    out = C.Frame(fr.w, fr.h)
    for (x, y), c in fr.px.items():
        if 0 <= x + dx < fr.w and 0 <= y + dy < fr.h:
            out.px[(x + dx, y + dy)] = c
    return out


def fade(fr, keep):
    out = C.Frame(fr.w, fr.h)
    for (x, y), c in fr.px.items():
        if ((x * 7 + y * 13) % 10) / 10.0 < keep:
            out.px[(x, y)] = c
    return out


def topple(fr, foot_y, t, fall_right=True):
    out = C.Frame(fr.w, fr.h)
    ang = t * math.pi / 2 * (1 if fall_right else -1)
    ca, sa = math.cos(ang), math.sin(ang)
    piv = (fr.w / 2, foot_y)
    for (x, y), c in fr.px.items():
        rx, ry = x - piv[0], y - piv[1]
        nx, ny = piv[0] + rx * ca - ry * sa, piv[1] + rx * sa + ry * ca
        for ox, oy in ((0, 0), (0.5, 0), (0, 0.5)):
            X, Y = int(round(nx + ox)), int(round(ny + oy))
            if 0 <= X < fr.w and 0 <= Y < fr.h:
                out.px[(X, Y)] = c
    return out


def sheet(path, frames_by_row):
    cols = max(len(r) for r in frames_by_row)
    w, h = frames_by_row[0][0].w, frames_by_row[0][0].h
    im = Image.new("RGBA", (cols * w, len(frames_by_row) * h), (0, 0, 0, 0))
    for r, row in enumerate(frames_by_row):
        for i, fr in enumerate(row):
            im.alpha_composite(fr.image(), (i * w, r * h))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save(path)


def directional(fn, n):
    rows = []
    for facing in ROWS:
        if facing == "left":
            rows.append([mirror(fr) for fr in rows[2]])
        else:
            rows.append([fn(facing, i) for i in range(n)])
    return rows


def slime_frame(pal, facing, sx, sy, lift=0, big=False, eyes=True, puddle=0.0):
    light, mid, dark, deep = pal
    f = C.Frame(32, 32)
    bottom = (22 if big else 21) - lift
    w = (11.0 if big else 7.5) * sx
    h = (9.0 if big else 6.0) * sy
    cx = 16
    for y in range(int(bottom - 2 * h) - 1, bottom + 1):
        for x in range(int(cx - w) - 1, int(cx + w) + 2):
            dx = (x + 0.5 - cx) / w
            dy = (y + 0.5 - (bottom - h * 0.85)) / h
            top_round = dy < 0 and dx * dx + dy * dy * 1.05 <= 1.0
            base = dy >= 0 and abs(dx) <= 1.0 - dy * dy * 0.2 and y <= bottom
            if not (top_round or base):
                continue
            lit = dx * 0.5 + dy * 0.7
            col = light if lit < -0.55 else (mid if lit < 0.25 else (dark if lit < 0.75 else deep))
            f.put(x, y, col)
    if puddle:
        return f
    hx, hy = int(cx - w * 0.45), int(bottom - h * 1.45)
    f.put(hx, hy, WHITE)
    f.put(hx + 1, hy, WHITE)
    f.put(hx, hy + 1, light)
    if eyes and facing != "up":
        off = {"down": 0, "right": 3, "left": -3}[facing]
        ey = int(bottom - h * 0.75)
        gap = 3 if not big else 4
        for ex in (cx - gap + off, cx + gap - 1 + off):
            if facing == "right" and ex < cx - 1:
                continue
            f.put(ex, ey, C.INK)
            f.put(ex, ey - 1, C.INK)
        if facing == "down":
            f.put(cx - 1, ey + 2, deep)
            f.put(cx, ey + 2, deep)
            f.put(cx - gap - 1, ey + 1, (255, 150, 170))
            f.put(cx + gap, ey + 1, (255, 150, 170))
    f.outline(OUTLINE)
    return f


def build_slime(name, pal, out, big=False):
    idle_s = [(1.0, 1.0), (1.04, 0.96), (1.08, 0.9), (1.04, 0.96)]
    walk = [(1.12, 0.84, 0), (0.92, 1.1, 2), (0.9, 1.12, 4), (1.0, 1.0, 1)]
    sub = "Big_Slime" if big else "Slime"
    root = os.path.join(out, "Slimes", name, sub)
    sheet(os.path.join(root, "Idle.png"), directional(lambda d, i: slime_frame(pal, d, *idle_s[i], big=big), 4))
    sheet(os.path.join(root, "Walk.png"), directional(lambda d, i: slime_frame(pal, d, walk[i][0], walk[i][1], walk[i][2], big=big), 4))
    dmg = lambda d, i: shift(flash(slime_frame(pal, d, [1.2, 1.1, 1.0, 1.0][i], [0.8, 0.9, 1.0, 1.0][i], big=big), [0.8, 0.45, 0.15, 0.0][i]), [0, 1, 1, 0][i] * (-1 if d == "right" else 1), 0)
    sheet(os.path.join(root, "Damage.png"), directional(dmg, 4))
    spread = [1.1, 1.2, 1.3, 1.35] if big else [1.2, 1.5, 1.8, 2.0]
    dead = lambda d, i: fade(slime_frame(pal, d, spread[i], [0.8, 0.5, 0.3, 0.2][i], big=big, eyes=i < 1), [1.0, 0.9, 0.6, 0.3][i])
    sheet(os.path.join(root, "Dead.png"), directional(dead, 4))


def myco_frame(pal, facing, bob=0, step=0, lunge=0, squash=0.0, spores=0):
    cl, cm, cd = pal
    f = C.Frame(32, 32)
    foot = 26
    lean = lunge if facing == "right" else 0
    dy = -lunge if facing == "down" else (lunge if facing == "up" else 0)
    body_top = foot - 12 + bob + dy
    stem, stem_d = (244, 232, 206), (204, 182, 150)
    for i, lx in enumerate((13, 17)):
        off = step if i == 0 else -step
        if facing == "right":
            lx = 15 + (off if i == 0 else -off) - (1 if i else 0)
        f.rect(lx, foot - 2 - (1 if (off > 0 and facing != "right") else 0), lx + 1, foot, stem_d if i else stem)
        f.rect(lx - (0 if i else 1), foot, lx + 1 + (1 if i else 0), foot, (120, 84, 60))
    for y in range(body_top + 3, foot - 1):
        for x in range(12 + lean, 21 + lean):
            if (y == body_top + 3 and x in (12 + lean, 20 + lean)):
                continue
            f.put(x, y, stem if x < 18 + lean else stem_d)
    if facing in ("down", "right"):
        ex = 15 + lean + (2 if facing == "right" else 0)
        ey = body_top + 7
        f.put(ex, ey, C.INK)
        f.put(ex + (3 if facing == "down" else 2), ey, C.INK)
        f.put(ex, ey - 1, C.INK)
        f.put(ex + (3 if facing == "down" else 2), ey - 1, C.INK)
        f.put(ex + 1 + (1 if facing == "down" else 0), ey + 2, (190, 110, 100))
    cw = 7.5 * (1 + squash * 0.15)
    ch = 5.0 * (1 - squash * 0.2)
    ccx = 16 + lean
    cy = body_top + 3
    for y in range(int(cy - ch * 1.6), cy + 2):
        for x in range(int(ccx - cw) - 1, int(ccx + cw) + 2):
            dx = (x + 0.5 - ccx) / cw
            dyy = (y + 0.5 - cy) / ch
            if dyy > 0.3 or dx * dx + dyy * dyy > 1.0:
                continue
            lit = dx * 0.55 + dyy * 0.6
            f.put(x, y, cl if lit < -0.5 else (cm if lit < 0.2 else cd))
    for x in range(int(ccx - cw), int(ccx + cw) + 1):
        f.put(x, cy + 1, cd)
    for sx, sy in ((-0.45, -0.9), (0.25, -1.2), (0.55, -0.55), (-0.1, -0.45)):
        px, py = int(ccx + sx * cw), int(cy + sy * ch)
        if (px, py) in f.px:
            f.put(px, py, (252, 246, 232))
            f.put(px + 1, py, (232, 222, 206))
    f.outline(OUTLINE)
    for k in range(spores):
        a = k * 2.1 + spores
        f.put(ccx + math.cos(a) * (cw + 2 + k), cy - ch + math.sin(a) * 4, (236, 240, 190))
    return f


def build_myconid(name, pal, out):
    root = os.path.join(out, "Myconid", name)
    sheet(os.path.join(root, "Idle.png"), directional(lambda d, i: myco_frame(pal, d, bob=[0, 0, 1, 1][i], squash=[0, 0, 0.3, 0.3][i]), 4))
    sheet(os.path.join(root, "Walk.png"), directional(lambda d, i: myco_frame(pal, d, bob=[0, 1, 0, 0, 1, 0][i], step=[1, 0, -1, -1, 0, 1][i]), 6))
    att = lambda d, i: myco_frame(pal, d, bob=[1, 2, 0, 0, 1, 0][i], lunge=[0, -1, 3, 3, 1, 0][i], squash=[0.4, 0.6, 0, 0, 0.2, 0][i], spores=[0, 0, 4, 6, 3, 0][i])
    sheet(os.path.join(root, "Attack.png"), directional(att, 6))
    dmg = lambda d, i: flash(shift(myco_frame(pal, d, squash=0.5 if i < 2 else 0), [0, 1, 1, 0][i], 0), [0.8, 0.45, 0.15, 0][i])
    sheet(os.path.join(root, "Damage.png"), directional(dmg, 4))
    dead = lambda d, i: fade(topple(myco_frame(pal, d, squash=0.4), 26, [0.0, 0.35, 0.75, 1.0, 1.0][i]), [1, 1, 1, 0.7, 0.35][i])
    sheet(os.path.join(root, "Dead.png"), directional(dead, 5))


def goblin_render(facing, pose):
    f = C.render(GOBLIN, "side" if facing in ("right", "left") else facing, pose)
    return f


def gob_dir(d):
    return "side" if d == "right" else d


def spear_pose(d, i):
    sd = gob_dir(d)
    p = C.Pose(tool="spear", bob=[0, 0, 1, 0, 0, 0][i])
    sh = C.shoulder_of(sd, p)
    if sd == "side":
        reach = [1, -1, 5, 7, 4, 1][i]
        p.hand_near = (sh[0] + reach, sh[1] + 3)
        p.hand_far = (sh[0] + reach - 3, sh[1] + 3)
        p.tool_angle = 0.0
        if i == 3:
            p.arc = ((sh[0] + reach + 14, sh[1] + 3), 2, -1.2, 1.2, False)
    elif sd == "down":
        reach = [0, -2, 4, 6, 3, 0][i]
        p.hand_near = (sh[0] + 3, sh[1] + 3 + reach)
        p.tool_angle = math.pi / 2
    else:
        reach = [0, 2, -4, -6, -3, 0][i]
        p.hand_near = (sh[0] - 3, sh[1] + reach)
        p.tool_angle = -math.pi / 2
    return p


def bomb_draw(f, at, fuse_on=True):
    x, y = at
    for dy in range(-2, 3):
        for dx in range(-2, 3):
            if dx * dx + dy * dy <= 5:
                f.put(x + dx, y + dy, (70, 66, 90) if dx + dy < 0 else (40, 36, 56))
    f.put(x - 1, y - 1, (150, 146, 180))
    f.put(x + 1, y - 3, (120, 90, 60))
    if fuse_on:
        f.put(x + 2, y - 4, (255, 220, 90))
        f.put(x + 2, y - 5, (255, 140, 60))


def build_goblins(out):
    root = os.path.join(out, "Goblins")
    idle = lambda d, i: goblin_render(d, C.idle(gob_dir(d), i))
    walk = lambda d, i: goblin_render(d, C.walk(gob_dir(d), i))
    def damage(d, i):
        fr = goblin_render(d, C.Pose(bob=1 if i in (1, 2) else 0))
        return flash(shift(fr, [0, -1, -1, 0][i], 0), [0.8, 0.45, 0.15, 0][i])
    def dead(d, i):
        fr = goblin_render(d, C.Pose(bob=[0, 1, 2, 2][i]))
        return fade(topple(fr, 26, [0, 0.4, 0.85, 1.0][i]), [1, 1, 0.8, 0.45][i])
    for kind in ("Spear_Goblin", "Archer_Goblin", "Bomb_Goblin"):
        base = os.path.join(root, kind)
        sheet(os.path.join(base, "Idle.png"), directional(idle, 4))
        sheet(os.path.join(base, "Walk.png"), directional(walk, 6))
        sheet(os.path.join(base, "Damage.png"), directional(damage, 4))
        sheet(os.path.join(base, "Dead.png"), directional(dead, 4))
    sheet(os.path.join(root, "Spear_Goblin", "Spear.png"), directional(lambda d, i: goblin_render(d, spear_pose(d, i)), 6))
    sheet(os.path.join(root, "Archer_Goblin", "Bow.png"), directional(lambda d, i: goblin_render(d, C.bow(gob_dir(d), i)), 7))
    def holding(d, pose):
        fr = goblin_render(d, pose)
        sd = gob_dir(d)
        hand = pose.hand_near or (C.shoulder_of(sd, pose)[0], C.shoulder_of(sd, pose)[1] + 3)
        if sd != "up":
            bomb_draw(fr, (int(hand[0]) + (2 if sd == "side" else 0), int(hand[1]) + 1))
            fr.outline(OUTLINE)
        return fr
    sheet(os.path.join(root, "Bomb_Goblin", "Idle_bomb.png"), directional(lambda d, i: holding(d, C.idle(gob_dir(d), i)), 4))
    sheet(os.path.join(root, "Bomb_Goblin", "Walk_bomb.png"), directional(lambda d, i: holding(d, C.walk(gob_dir(d), i)), 6))
    def throw(d, i):
        sd = gob_dir(d)
        p = C.Pose(bob=[0, 1, 0, 0, 0][i])
        sh = C.shoulder_of(sd, p)
        arm = [(-1, 1), (-3, -4), (1, -5), (5, -1), (3, 3)][i]
        if sd == "side":
            p.hand_near = (sh[0] + arm[0], sh[1] + arm[1])
        elif sd == "down":
            p.hand_near = (sh[0] + 1, sh[1] - arm[1] - 2)
        else:
            p.hand_near = (sh[0] - 1, sh[1] + arm[1])
        fr = goblin_render(d, p)
        if i < 3:
            bomb_draw(fr, (int(p.hand_near[0]), int(p.hand_near[1]) - 1))
            fr.outline(OUTLINE)
        elif i == 3:
            if sd == "side":
                bomb_draw(fr, (int(p.hand_near[0]) + 6, int(p.hand_near[1]) - 3))
            elif sd == "down":
                bomb_draw(fr, (int(p.hand_near[0]), int(p.hand_near[1]) + 5))
        return fr
    sheet(os.path.join(root, "Bomb_Goblin", "Throw_a_bomb.png"), directional(throw, 5))


def bloom_frame(open_amt=0.3, sway=0.0, bite=0, flash_amt=0.0, wilt=0.0):
    f = C.Frame(48, 48)
    stem_l, stem_d = (110, 170, 80), (64, 116, 62)
    petal = ((214, 150, 250), (162, 96, 214), (104, 56, 160))
    foot = 46
    for k in range(16):
        t = k / 15
        x = 24 + math.sin(t * 2.4 + sway) * 2.5 * (1 - t) + wilt * t * t * 10
        y = foot - k
        f.put(x, y, stem_l)
        f.put(x + 1, y, stem_d)
    for side in (-1, 1):
        for k in range(8):
            f.put(24 + side * (k + 1), foot - 3 - abs(4 - k) * 0.6 + (k > 5) * 0, stem_l if k < 4 else stem_d)
            f.put(24 + side * (k + 1), foot - 2 - abs(4 - k) * 0.6, stem_d)
    hx = 24 + math.sin(2.4 + sway) * 0 + wilt * 10 + bite
    hy = foot - 25 + wilt * 12
    for a in range(8):
        ang = a / 8 * math.tau + sway * 0.2
        pcx, pcy = hx + math.cos(ang) * 8.5, hy + math.sin(ang) * 7.5
        for yy in range(int(pcy - 4), int(pcy + 5)):
            for xx in range(int(pcx - 4), int(pcx + 5)):
                ddx, ddy = xx + 0.5 - pcx, yy + 0.5 - pcy
                along = ddx * math.cos(ang) + ddy * math.sin(ang)
                across = -ddx * math.sin(ang) + ddy * math.cos(ang)
                if (along / 4.2) ** 2 + (across / 2.6) ** 2 > 1.0:
                    continue
                lit = -ddx * 0.3 - ddy * 0.4 + along * 0.2
                f.put(xx, yy, petal[0] if lit > 0.6 else (petal[1] if lit > -0.6 else petal[2]))
    gape = 3 + open_amt * 6
    for y in range(int(hy - 7), int(hy + 8)):
        for x in range(int(hx - 8), int(hx + 9)):
            dx, dy = (x - hx) / 7.5, (y - hy) / 6.8
            if dx * dx + dy * dy <= 1.0:
                f.put(x, y, (124, 40, 90) if abs(dy) * 5 < gape * 0.5 else (196, 70, 120))
    for x in range(int(hx - 6), int(hx + 7), 2):
        f.put(x, hy - gape * 0.5, (250, 246, 230))
        f.put(x + 1, hy + gape * 0.5, (250, 246, 230))
    f.put(hx - 2, hy - 4, (255, 220, 120))
    f.put(hx + 2, hy - 4, (255, 220, 120))
    f.outline(OUTLINE)
    if flash_amt:
        f = flash(f, flash_amt)
    return f


def build_bloom(out):
    root = os.path.join(out, "Venom_Bloom", "Purple")
    sheet(os.path.join(root, "Idle.png"), [[bloom_frame(0.2 + 0.1 * i, sway=[0, 0.4, 0.8][i]) for i in range(3)]])
    sheet(os.path.join(root, "Attack.png"), [[bloom_frame([0.6, 1.0, 0.3, 0.1][i], bite=[-2, 4, 6, 1][i]) for i in range(4)]])
    sheet(os.path.join(root, "Damage.png"), [[bloom_frame(0.5, flash_amt=[0.8, 0.3][i], bite=[-2, -1][i]) for i in range(2)]])
    sheet(os.path.join(root, "Dead.png"), [[fade(bloom_frame(0.0, wilt=[0, 0.3, 0.6, 0.9, 1.0][i]), [1, 1, 0.8, 0.5, 0.25][i]) for i in range(5)]])


def blob(f, cx, cy, rx, ry, ramp, tilt=(-0.5, -0.7)):
    for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
            if dx * dx + dy * dy > 1.0:
                continue
            lit = dx * tilt[0] + dy * tilt[1]
            f.put(x, y, ramp[0] if lit > 0.35 else (ramp[1] if lit > -0.45 else ramp[2]))


def eyes(f, pts, col=C.INK, glint=True):
    for x, y in pts:
        f.put(x, y, col)
        if glint:
            f.put(x, y - 1, col)


def shadow(f, cx, cy, rx):
    for x in range(int(cx - rx), int(cx + rx) + 1):
        f.put(x, cy, (34, 40, 40, 90))


BOAR = ((176, 128, 96), (130, 88, 66), (86, 56, 48))
THORN = ((170, 226, 110), (100, 170, 76), (52, 110, 60))
TUSK = (250, 246, 230)


def boar_frame(facing, bob=0, step=0, lunge=0, head_down=0):
    f = C.Frame(32, 32)
    foot = 26
    if facing == "right":
        bx = 14 + lunge
        by = 19 + bob
        for i, lx in enumerate((bx - 6, bx - 3, bx + 3, bx + 6)):
            off = step if i % 2 == 0 else -step
            f.rect(lx + off, by + 3, lx + off + 1, foot, BOAR[2] if i in (1, 3) else BOAR[1])
        blob(f, bx, by, 9, 5.5, BOAR)
        hx, hy = bx + 9, by + head_down
        blob(f, hx, hy, 4.2, 3.8, BOAR)
        f.rect(hx + 3, hy, hx + 5, hy + 2, (220, 150, 140))
        f.put(hx + 5, hy + 1, BOAR[2])
        f.put(hx + 3, hy + 3, TUSK)
        f.put(hx + 4, hy + 2, TUSK)
        eyes(f, [(hx + 1, hy - 1)], glint=False)
        f.put(hx - 1, hy - 4, BOAR[1])
        f.put(hx - 2, hy - 5, BOAR[2])
        for k, x in enumerate(range(bx - 7, bx + 6, 3)):
            hgt = 3 + (k % 2)
            for t in range(hgt):
                f.put(x + t // 2, by - 5 - t, THORN[0] if t == hgt - 1 else THORN[1])
        f.put(bx - 10, by - 2, BOAR[2])
        f.put(bx - 11, by - 3, BOAR[2])
    else:
        bx, by = 16, 18 + bob
        legs = (bx - 6, bx - 3, bx + 2, bx + 5)
        for i, lx in enumerate(legs):
            off = (step if i % 2 == 0 else -step) if facing != "right" else 0
            f.rect(lx, by + 3 + (1 if off > 0 else 0), lx + 1, foot - (1 if off > 0 else 0), BOAR[1 if i < 2 else 2])
        blob(f, bx, by, 8.5, 6.5, BOAR)
        for k, x in enumerate(range(bx - 6, bx + 7, 3)):
            hgt = 3 + (k % 2)
            for t in range(hgt):
                f.put(x, by - 6 - t + (2 if facing == "down" else 0), THORN[0] if t == hgt - 1 else THORN[1])
        if facing == "down":
            hy = by + 2 + head_down + lunge // 2
            blob(f, bx, hy, 5, 4.2, BOAR)
            f.rect(bx - 2, hy + 2, bx + 1, hy + 4, (220, 150, 140))
            f.put(bx - 1, hy + 3, BOAR[2])
            f.put(bx, hy + 3, BOAR[2])
            f.put(bx - 4, hy + 4, TUSK)
            f.put(bx + 3, hy + 4, TUSK)
            f.put(bx - 4, hy + 3, TUSK)
            f.put(bx + 3, hy + 3, TUSK)
            eyes(f, [(bx - 3, hy - 1), (bx + 2, hy - 1)], glint=False)
            f.put(bx - 5, hy - 4, BOAR[2])
            f.put(bx + 4, hy - 4, BOAR[2])
        else:
            f.put(bx, by + 5, BOAR[2])
            f.put(bx, by + 6, BOAR[2])
    f.outline(OUTLINE)
    return f


SCORP = ((246, 210, 140), (214, 160, 90), (150, 100, 60))
STING = (90, 50, 70)


def scorpion_frame(facing, bob=0, step=0, strike=0.0, claw=0):
    f = C.Frame(32, 32)
    if facing == "right":
        bx, by = 13, 22 + bob
        for i in range(3):
            lx = bx - 4 + i * 4
            off = step if i % 2 else -step
            f.line(lx, by + 1, lx - 2 + off, by + 4, SCORP[2])
            f.line(lx + 1, by + 1, lx + 3 + off, by + 4, SCORP[2])
        for k in range(4):
            blob(f, bx - 3 + k * 3, by, 2.4, 2.2, SCORP)
        seg = []
        for k in range(7):
            t = k / 6
            a = math.pi * (1.0 - t * (1.15 - strike * 0.6))
            seg.append((bx - 6 + math.cos(a) * 6 + strike * t * 10, by - 4 - math.sin(a) * 7 * (1 - strike * 0.4)))
        for x, y in seg:
            blob(f, x, y, 1.7, 1.6, SCORP)
        sx, sy = seg[-1]
        f.put(sx + 1, sy + 1, STING)
        f.put(sx + 2, sy + 2, STING)
        cx = bx + 9 + claw
        f.line(bx + 5, by, cx - 1, by - 1, SCORP[1])
        blob(f, cx, by - 1, 2.3, 1.8, SCORP)
        f.put(cx + 2, by - 2, SCORP[2])
        f.put(cx + 2, by, SCORP[2])
        eyes(f, [(bx + 6, by - 2)], glint=False)
    else:
        bx, by = 16, 21 + bob
        for i in range(3):
            off = step if i % 2 else -step
            f.line(bx - 3, by - 2 + i * 2, bx - 7, by + i * 2 + off, SCORP[2])
            f.line(bx + 3, by - 2 + i * 2, bx + 7, by + i * 2 - off, SCORP[2])
        front = 1 if facing == "down" else -1
        for side in (-1, 1):
            cx, cy = bx + side * 5, by + front * (6 + claw)
            f.line(bx + side * 2, by + front * 2, cx, cy, SCORP[1])
            blob(f, cx, cy, 2.0, 2.0, SCORP)
            f.put(cx + side, cy + front * 2, SCORP[2])
        blob(f, bx, by, 4, 4.5, SCORP)
        tail_y = by - front * 2
        for k in range(5):
            y = tail_y - front * 0 - k * 2.2 - (strike * 4 * (k / 4) if facing == "down" else 0)
            blob(f, bx, y - 2, 1.8, 1.6, SCORP)
        ty = tail_y - 13 - strike * 3
        if facing == "down":
            ty += strike * 10
        f.put(bx, ty, STING)
        f.put(bx, ty - 1, STING)
        if facing == "down":
            eyes(f, [(bx - 1, by + 2), (bx + 1, by + 2)], glint=False)
    f.outline(OUTLINE)
    return f


ROCKS = ((180, 178, 190), (130, 128, 146), (84, 82, 102))
MOSS = (110, 170, 80)
GLOW = (130, 250, 240)


def golem_frame(facing, bob=0, step=0, arms=0, slam=0):
    f = C.Frame(48, 48)
    foot = 44
    cx = 24
    for i, lx in enumerate((cx - 7, cx + 3)):
        off = step if i == 0 else -step
        lift = 1 if off > 0 else 0
        for y in range(foot - 9 - lift, foot + 1 - lift):
            for x in range(lx, lx + 5):
                f.put(x + (off if facing == "right" else 0), y, ROCKS[1] if x < lx + 3 else ROCKS[2])
    by = foot - 18 + bob + slam
    blob(f, cx, by, 11, 9, ROCKS)
    for p in ((cx - 6, by - 6), (cx - 3, by - 7), (cx + 2, by - 8), (cx - 8, by - 3)):
        f.put(*p, MOSS)
        f.put(p[0] + 1, p[1], MOSS)
    f.line(cx - 2, by + 1, cx + 3, by + 5, ROCKS[2])
    hy = by - 10 + slam // 2
    if facing != "up":
        hx = cx + (4 if facing == "right" else 0)
        blob(f, hx, hy, 5.5, 4.5, ROCKS)
        if facing == "right":
            f.rect(hx + 2, hy - 1, hx + 3, hy, GLOW)
        else:
            f.rect(hx - 3, hy - 1, hx - 2, hy, GLOW)
            f.rect(hx + 2, hy - 1, hx + 3, hy, GLOW)
        f.put(hx - 1, hy - 4, MOSS)
        f.put(hx, hy - 4, MOSS)
    else:
        blob(f, cx, hy, 5.5, 4.5, ROCKS)
        f.rect(cx - 3, hy - 4, cx + 2, hy - 3, MOSS)
    raise_y = -arms * 5
    for side in ((-1, 1) if facing != "right" else (1,)):
        ax = cx + side * 13 if facing != "right" else cx + 7
        ay = by - 2 + raise_y + slam
        f.line(cx + side * 9, by - 4, ax, ay, ROCKS[2], 2)
        blob(f, ax + (side if facing != "right" else 2), ay + 4, 4.5, 4.2, ROCKS)
    f.outline(OUTLINE)
    return f


ICE = ((236, 252, 255), (160, 220, 250), (90, 150, 220))


def wisp_frame(facing, bob=0, phase=0.0, charge=0.0, flash_amt=0.0):
    f = C.Frame(32, 32)
    cx, cy = 16, 14 + bob
    for y in range(cy - 9, cy + 9):
        t = (y - (cy - 9)) / 17
        half = math.sin(min(t, 0.75) / 0.75 * math.pi / 2) * 6 * (1 - max(0, t - 0.7) * 2.5)
        wob = math.sin(phase + y * 0.6) * (1 if t > 0.6 else 0)
        for x in range(int(cx - half + wob), int(cx + half + wob) + 1):
            d = abs(x + 0.5 - cx - wob) / max(half, 0.5)
            f.put(x, y, ICE[0] if d < 0.35 and t < 0.6 else (ICE[1] if d < 0.75 else ICE[2]))
    if facing != "up":
        off = 2 if facing == "right" else 0
        eyes(f, [(cx - 2 + off, cy - 1), (cx + 2 + off, cy - 1)], (40, 70, 130))
        f.put(cx + off, cy + 2, (40, 70, 130))
    for k in range(3):
        a = phase + k * math.tau / 3
        r = 9 - charge * 4
        sx, sy = cx + math.cos(a) * r, cy + 2 + math.sin(a) * r * 0.45
        f.put(sx, sy, ICE[0])
        f.put(sx, sy - 1, ICE[1])
        f.put(sx, sy + 1, ICE[2])
    if charge > 0.6:
        fx = cx + (7 if facing == "right" else 0)
        fy = cy + (5 if facing == "down" else (-9 if facing == "up" else 0))
        for dx, dy in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
            f.put(fx + dx, fy + dy, WHITE if (dx, dy) == (0, 0) else ICE[0])
    f.outline((40, 60, 110))
    for x in range(12, 21):
        f.put(x, 27, (60, 90, 120, 80))
    if flash_amt:
        f = flash(f, flash_amt)
    return f


TOAD = ((170, 200, 90), (112, 150, 66), (66, 98, 56))
BELLY = ((246, 236, 180), (220, 204, 140), (180, 160, 110))


def toad_frame(facing, lift=0, squash=0.0, tongue=0):
    f = C.Frame(32, 32)
    foot = 26 - lift
    if lift:
        for x in range(10, 23):
            f.put(x, 26, (34, 40, 40, 90))
    rx, ry = 8.5 * (1 + squash * 0.25), 6 * (1 - squash * 0.3)
    cy = foot - ry
    if facing == "right":
        f.rect(9, foot - 2, 14, foot, TOAD[2])
        f.rect(18, foot - 1, 21, foot, TOAD[1])
        blob(f, 15, cy, rx, ry, TOAD)
        blob(f, 18, cy + 2, 4, 3, BELLY)
        blob(f, 19, cy - ry + 1, 2.2, 2.2, TOAD)
        eyes(f, [(20, int(cy - ry + 1))])
        f.line(17, int(cy + 1), 23, int(cy + 1), (90, 50, 60))
        if tongue:
            f.line(23, int(cy + 1), 23 + tongue, int(cy + 1), (240, 110, 130))
            f.put(23 + tongue, int(cy), (240, 110, 130))
        for p in ((11, int(cy - 3)), (14, int(cy - 4)), (12, int(cy))):
            f.put(*p, TOAD[2])
    else:
        for side in (-1, 1):
            f.rect(16 + side * 8 - 1, foot - 2, 16 + side * 8 + 1, foot, TOAD[2])
        blob(f, 16, cy, rx, ry, TOAD)
        if facing == "down":
            blob(f, 16, cy + 2, rx * 0.6, ry * 0.5, BELLY)
            f.line(12, int(cy + 1), 20, int(cy + 1), (90, 50, 60))
            if tongue:
                f.line(16, int(cy + 1), 16, int(cy + 1) + tongue // 2, (240, 110, 130))
        for side in (-1, 1):
            ex, ey = 16 + side * 4, int(cy - ry + 1)
            blob(f, ex, ey, 2.2, 2.2, TOAD)
            if facing == "down":
                f.put(ex, ey, C.INK)
        if facing == "up":
            for p in ((13, int(cy - 2)), (18, int(cy - 1)), (16, int(cy + 2))):
                f.put(*p, TOAD[2])
    f.outline(OUTLINE)
    return f


BAT = ((110, 90, 120), (72, 56, 86), (42, 32, 56))
EMBER = ((255, 236, 150), (255, 160, 60), (220, 80, 40))


def bat_frame(facing, flap=0.0, bob=0, dive=0):
    f = C.Frame(32, 32)
    cx, cy = 16, 12 + bob + dive
    span = 11
    up = math.sin(flap) * 5
    for side in ((-1, 1) if facing != "right" else (-1,)):
        tip = (cx + side * span, cy - up)
        if facing == "right":
            tip = (cx - 6, cy - up * 1.2)
        for k in range(10):
            t = k / 9
            x = cx + (tip[0] - cx) * t
            y = cy + (tip[1] - cy) * t
            for d in range(0, int(4 * (1 - t)) + 2):
                f.put(x, y + d, BAT[1] if d < 2 else BAT[2])
        for k in range(3):
            f.put(tip[0] - side * k * 3, tip[1] + 3 + (k % 2), EMBER[2])
    blob(f, cx + (2 if facing == "right" else 0), cy + 1, 4, 4.2, BAT)
    hx = cx + (4 if facing == "right" else 0)
    for side in ((-1, 1) if facing != "right" else (0,)):
        f.put(hx + side * 2, cy - 4, BAT[1])
        f.put(hx + side * 2, cy - 5, BAT[2])
    if facing != "up":
        if facing == "right":
            f.put(hx + 2, cy, EMBER[0])
            f.put(hx + 3, cy + 2, (250, 246, 236))
        else:
            f.put(hx - 2, cy, EMBER[0])
            f.put(hx + 2, cy, EMBER[0])
            f.put(hx - 1, cy + 3, (250, 246, 236))
            f.put(hx + 1, cy + 3, (250, 246, 236))
    f.put(cx, cy + 5, EMBER[1])
    f.outline(OUTLINE)
    for x in range(12, 21):
        f.put(x, 27, (34, 30, 40, 90))
    for k in range(2):
        f.put(cx - 2 + k * 5, cy + 7 + int(flap * 2 + k) % 3, EMBER[k])
    return f


def creature(root, draw, idle, walk, attack, foot_y, die="topple"):
    sheet(os.path.join(root, "Idle.png"), directional(lambda d, i: draw(d, **idle[i]), len(idle)))
    sheet(os.path.join(root, "Walk.png"), directional(lambda d, i: draw(d, **walk[i]), len(walk)))
    sheet(os.path.join(root, "Attack.png"), directional(lambda d, i: draw(d, **attack[i]), len(attack)))
    dmg = lambda d, i: flash(shift(draw(d, **idle[0]), [0, -1, -1, 0][i] * (1 if d != "right" else 1), 0), [0.8, 0.45, 0.15, 0][i])
    sheet(os.path.join(root, "Damage.png"), directional(dmg, 4))
    if die == "topple":
        dead = lambda d, i: fade(topple(draw(d, **idle[0]), foot_y, [0, 0.4, 0.85, 1, 1][i]), [1, 1, 0.8, 0.5, 0.25][i])
    else:
        dead = lambda d, i: fade(shift(draw(d, **idle[0]), 0, [0, 2, 4, 6, 8][i]), [1, 0.8, 0.6, 0.4, 0.2][i])
    sheet(os.path.join(root, "Dead.png"), directional(dead, 5))


def build_new(out):
    S = lambda **k: k
    creature(os.path.join(out, "Thorn_Boar"), boar_frame,
             [S(bob=b) for b in (0, 0, 1, 1)],
             [S(step=s, bob=b) for s, b in ((1, 0), (0, 1), (-1, 0), (-1, 0), (0, 1), (1, 0))],
             [S(head_down=h, lunge=l, step=s) for h, l, s in ((1, -1, 0), (2, -2, 0), (1, 3, 1), (0, 5, -1), (0, 4, 1), (0, 0, 0))], 26)
    creature(os.path.join(out, "Sand_Scorpion"), scorpion_frame,
             [S(bob=b, strike=0.0) for b in (0, 0, 1, 1)],
             [S(step=s) for s in (1, 0, -1, -1, 0, 1)],
             [S(strike=t, claw=c) for t, c in ((0.0, 1), (-0.2, 2), (0.6, 0), (1.0, -1), (0.6, 0), (0.0, 0))], 25)
    creature(os.path.join(out, "Stone_Golem"), golem_frame,
             [S(bob=b) for b in (0, 0, 1, 1)],
             [S(step=s, bob=b) for s, b in ((1, 0), (0, 1), (-1, 0), (-1, 0), (0, 1), (1, 0))],
             [S(arms=a, slam=sl) for a, sl in ((0.5, 0), (1.0, -1), (1.4, -2), (-0.6, 3), (-0.6, 2), (0, 0))], 44)
    creature(os.path.join(out, "Frost_Wisp"), wisp_frame,
             [S(bob=b, phase=p) for b, p in ((0, 0), (-1, 1.5), (-1, 3), (0, 4.5))],
             [S(bob=b, phase=p) for b, p in ((0, 0), (-1, 1), (-1, 2), (0, 3), (1, 4), (1, 5))],
             [S(charge=c, phase=p, bob=-1) for c, p in ((0.2, 0), (0.5, 1), (0.8, 2), (1.0, 3), (0.4, 4), (0.0, 5))], 27, die="sink")
    creature(os.path.join(out, "Bog_Toad"), toad_frame,
             [S(squash=q) for q in (0, 0.1, 0.2, 0.1)],
             [S(lift=l, squash=q) for l, q in ((0, 0.3), (3, -0.2), (5, -0.2), (3, 0), (0, 0.35), (0, 0.1))],
             [S(lift=l, squash=q, tongue=t) for l, q, t in ((0, 0.4, 0), (4, -0.3, 0), (7, -0.2, 0), (2, 0.0, 0), (0, 0.5, 6), (0, 0.2, 3))], 26)
    creature(os.path.join(out, "Ember_Bat"), bat_frame,
             [S(flap=a, bob=b) for a, b in ((0, 0), (1.6, -1), (3.1, 0), (4.7, 1))],
             [S(flap=a, bob=b) for a, b in ((0, 0), (1.0, -1), (2.1, -1), (3.1, 0), (4.2, 1), (5.2, 1))],
             [S(flap=a, dive=dv) for a, dv in ((1.6, -2), (3.1, -3), (0, 3), (0.3, 6), (1.6, 3), (3.1, 0))], 27, die="sink")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--dst", required=True)
    args = p.parse_args()
    for name, pal in SLIMES.items():
        build_slime(name, pal, args.dst, big=name == "Golden")
    for name, pal in MYCONIDS.items():
        build_myconid(name, pal, args.dst)
    build_goblins(args.dst)
    build_bloom(args.dst)
    build_new(args.dst)
    print("enemies ok")


if __name__ == "__main__":
    main()
