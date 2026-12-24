from atlas import Atlas, centered, drawn, trimmed
from items import dry
from pack import BASE, INK, V2, blank, cut, flat, hue, save, sheet, stack

OUTDOOR = BASE / "Outdoor decoration"
DECOR = OUTDOOR / "Outdoor_Decor.png"
MOVING = OUTDOOR / "Outdoor_Decor_Animations/Other_Animations"
HOME = BASE / "Buildings/House_Decor"
TREES = BASE / "Trees"
DESERT = V2 / "Cute_Fantasy_Desert"
CAMP = V2 / "Cute_Fantasy_MilitaryCamp"


def cell(path, x, y, w=1, h=1):
    return flat(cut(path, x * 16, y * 16, w * 16, h * 16))


def chunks(im):
    im = flat(im)
    solid = [any(im.getpixel((x, y))[3] for y in range(im.height)) for x in range(im.width)] + [False]
    out, start = [], None
    for x, on in enumerate(solid):
        if on and start is None:
            start = x
        elif not on and start is not None:
            out.append(trimmed(im.crop((start, 0, x, im.height))))
            start = None
    return out


def leafy(h, s, v):
    return 60 < h < 200 and s > 0.2


def snowed(im):
    out = im.copy()
    px, src = out.load(), im.load()
    for x in range(im.width):
        depth = 0
        for y in range(im.height):
            r, g, b, a = src[x, y]
            if not a:
                depth = 0
            elif g > r and (r, g, b) != INK[:3]:
                lum = 0.299 * r + 0.587 * g + 0.114 * b
                depth += 1
                if depth < 5 + (x * 7) % 4 or lum > 88:
                    px[x, y] = (244, 250, 255, 255) if lum > 70 or depth < 3 else (184, 212, 236, 255)
            else:
                depth = 0
    return out


def swayed(im, reach):
    out = blank(im.width + 6, im.height)
    for y in range(im.height):
        d = round(reach * (1 - y / im.height) ** 1.5)
        out.paste(im.crop((0, y, im.width, y + 1)), (3 + d, y))
    return out


RUST = [(74, 30, 34), (128, 48, 36), (184, 78, 38), (224, 120, 48), (246, 170, 78)]


def rusted(im, only):
    import colorsys

    out = im.copy()
    px = out.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, a = px[x, y]
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            if a and only(h * 360, s, v):
                px[x, y] = (*RUST[min(4, max(0, int((v - 0.2) / 0.62 * 5)))], a)
    return out


def trees(a):
    def pick(name):
        found = next(p for p in V2.rglob(f"{name}.png"))
        return chunks(sheet(found))

    dark = lambda im: hue(im, 18, 1.05, 0.86, only=leafy)
    fall = lambda im: rusted(im, leafy)
    lush = lambda im: hue(im, -14, 1.1, 1.0, only=leafy)
    same = lambda im: im
    kinds = [
        ("scn_broad_0", "Big_Oak_Tree", same),
        ("scn_broad_1", "Medium_Oak_Tree", same),
        ("scn_broad_2", "Big_Fruit_Tree", same),
        ("scn_dark_0", "Big_Oak_Tree", dark),
        ("scn_dark_1", "Medium_Fruit_Tree", dark),
        ("scn_pine_0", "Big_Spruce_tree", same),
        ("scn_pine_1", "Medium_Spruce_Tree", same),
        ("scn_snow_0", "Big_Spruce_tree", snowed),
        ("scn_snow_1", "Medium_Spruce_Tree", snowed),
        ("scn_autumn_0", "Big_Oak_Tree", fall),
        ("scn_autumn_1", "Big_Birch_Tree", same),
        ("scn_dead_0", "Dead_tree", same),
        ("scn_dead_1", "HalfDead_tree", same),
        ("scn_deep_0", "Acacia_Tree", same),
        ("scn_deep_1", "Big_Fruit_Tree", lush),
        ("scn_palm_0", "Palm_Tree_1", same),
        ("scn_palm_1", "Palm_Tree_2", same),
    ]
    stump = pick("Acacia_Tree")[0]
    for key, name, paint in kinds:
        parts = pick(name)
        tree = paint(max(parts[:2], key=lambda im: im.height))
        a.add(key, swayed(tree, 0))
        for n, reach in enumerate([0, 3, -2, 1]):
            a.add(f"{key}_hit_{n}", swayed(tree, reach))
        foot = parts[0] if len(parts) > 1 else stump
        a.add(f"{key}_stump", centered(foot, tree.width + 6, foot.height, bottom=True))
    a.add("scn_logs", chunks(cut(DECOR, 0, 176, 64, 16))[1])
    a.add("scn_logpile", trimmed(cell(DECOR, 0, 23, 2, 2)))


SPARK = ["...w...", "...w...", "..www..", "wwwwwww", "..www..", "...w...", "...w..."]
DROP = ["..w..", ".wbb.", "wbbbb", "wbbbB", "bbbBB", ".bBB."]


def garnish(a):
    flowers = OUTDOOR / "Flowers.png"
    lava = next(V2.rglob("Volcano_Rocks.png"))
    spots = {
        "g_tuft": (DECOR, 6, 3),
        "g_flowers_pink": (flowers, 2, 6),
        "g_flowers_purple": (flowers, 3, 6),
        "g_flower_white": (DECOR, 4, 0),
        "g_blue_bush": (flowers, 4, 7),
        "g_bush": (DECOR, 3, 9),
        "g_mush_tan": (DECOR, 7, 2),
        "g_mush_tan2": (DECOR, 8, 2),
        "g_mush_blue": (DECOR, 2, 3),
        "g_mush_baby": (DECOR, 0, 3),
        "g_mush_baby2": (DECOR, 1, 3),
        "g_pebbles": (DECOR, 0, 5),
        "g_pebbles_stone": (DECOR, 3, 6),
        "g_pebbles_burnt": (lava, 2, 0),
        "g_leaf_spray": (DECOR, 5, 9),
        "g_cactus": (DESERT / "Props/Cactus.png", 10, 1),
        "g_dead_bush": (DESERT / "Props/Dead_bush.png", 1, 0),
        "g_fern": (DECOR, 4, 22),
    }
    for key, (path, x, y) in spots.items():
        a.add(key, cell(path, x, y), trim=True)
    a.add("g_driftwood", chunks(cut(DECOR, 0, 112, 64, 16))[1])
    a.add("g_sparkle", drawn(SPARK, {"w": (255, 252, 226)}))
    a.add("g_droplet", drawn(DROP, {"w": (214, 246, 255), "b": (92, 190, 240), "B": (40, 110, 190)}))
    fly = BASE / "Animals/Butterfly/Butterfly.png"
    for name, row in [("butterfly", 0), ("monarch", 3)]:
        for n in range(2):
            a.add(f"crit_{name}_{n}", cut(fly, n * 8, row * 8, 8, 8))
    for n in range(4):
        a.add(f"crit_bee_{n}", cell(BASE / "Animals/Bee/Bee_Flying_Animation.png", n, 0))


def soil(top, deep, light):
    im = blank(16, 16)
    for y in range(1, 15):
        inset = 1 if y in (1, 14) else 0
        for x in range(1 + inset, 15 - inset):
            im.putpixel((x, y), (*(deep if y % 4 == 0 else light if y % 4 == 1 and (x * 5 + y) % 7 < 4 else top), 255))
    return im


def bench():
    table = chunks(cut(HOME / "Tables.png", 64, 64, 48, 64))[0]
    tools = V2 / "Cute_Fantasy/Icons/No Outline/Tool_Icons_NO_Outline.png"
    im = blank(table.width, table.height + 6)
    im.paste(table, (0, 6))
    for x, at in [(3, (1, 1)), (4, (13, 0))]:
        im.alpha_composite(cell(tools, x, 0), at)
    return im


def notice_board():
    im = blank(32, 32)
    for x in range(32):
        for y in range(4, 24):
            edge = x in (0, 31) or y in (4, 23)
            rim = x in (1, 2, 29, 30) or y in (5, 6, 21, 22)
            im.putpixel((x, y), INK if edge else (145, 83, 59, 255) if rim else (228, 166, 114, 255))
    for x in (4, 5, 6, 7, 24, 25, 26, 27):
        for y in range(24, 32):
            im.putpixel((x, y), INK if x in (4, 7, 24, 27) or y == 31 else (116, 63, 57, 255))
    for px, py, w, h in [(5, 8, 8, 10), (15, 9, 6, 7), (23, 8, 5, 11)]:
        for x in range(w):
            for y in range(h):
                line = y in (3, 5, 7) and 0 < x < w - 1
                im.putpixel((px + x, py + y), (139, 155, 180, 255) if line else (249, 230, 207, 255))
        im.putpixel((px + w // 2, py), (228, 59, 68, 255))
    return im


def stall(color, frame=None):
    im = flat(cut(BASE / "Buildings/Buildings/Unique_Buildings/Stalls/Market_Stalls.png", color * 48, 0, 48, 48))
    if frame is None:
        return trimmed(im)
    seller = trimmed(flat(cut(DESERT / "NPC/Traders/Desert_Trader_1.png", frame * 32, 0, 32, 32)))
    behind = im.copy()
    top = 28
    out = blank(48, 48)
    out.alpha_composite(seller, (24 - seller.width // 2, top + 4 - seller.height + (0 if frame % 2 else 1)))
    out.alpha_composite(behind)
    return out.crop(im.getbbox())


def statue():
    return trimmed(flat(cut(V2 / "Cute_Fantasy_Dungeons/Objects/Dungeon_Objects.png", 8, 64, 40, 32)))


def village(a):
    homes = BASE / "Buildings/Buildings/Houses"
    houses = {
        "vil_house_0": "Wood/House_2_Wood_Base_Red",
        "vil_house_1": "Stone/House_3_Stone_Base_Blue",
        "vil_house_2": "Limestone/House_2_Limestone_Base_Black",
        "vil_house_3": "Wood/House_4_Wood_Green_Red",
        "vil_house_4": "Limestone/House_1_Limestone_Base_Red",
        "vil_house_5": "Wood/House_1_Wood_Red_Blue",
        "vil_house_6": "Stone/House_1_Stone_Base_Black",
    }
    for key, name in houses.items():
        a.add(key, flat(sheet(homes / f"{name}.png")), trim=True)
    for n in range(4):
        a.add(f"vil_fountain_{n}", flat(cut(MOVING / "Fountain_Anim.png", n * 64, 0, 32, 48)), trim=True)
        a.add(f"vil_stall_{n}", stall(0, n))
    a.add("vil_well", flat(sheet(OUTDOOR / "Well.png")), trim=True)
    a.add("vil_statue", statue())
    a.add("vil_lamp", cell(OUTDOOR / "Lanter_Posts.png", 2, 0, 1, 3), trim=True)
    a.add("vil_barrel_0", cell(OUTDOOR / "barrels.png", 0, 0, 1, 2), trim=True)
    a.add("vil_barrel_1", cell(OUTDOOR / "barrels.png", 1, 0, 1, 2), trim=True)
    a.add("vil_stack", chunks(cut(DECOR, 0, 256, 32, 32))[0])
    a.add("vil_board", notice_board())
    a.add("vil_news", cell(OUTDOOR / "barrels.png", 3, 2, 1, 2), trim=True)


def objects(a):
    a.add("grass", cell(DECOR, 6, 15, 1, 2), trim=True)
    a.add("sapling", cell(DECOR, 6, 2), trim=True)
    a.add("tree", chunks(sheet(next(V2.rglob("Medium_Oak_Tree.png"))))[1])
    a.add("rock", chunks(cut(DECOR, 96, 168, 32, 40))[0])
    a.add("log", chunks(cut(DECOR, 0, 112, 64, 16))[1])
    a.add("bench", bench())
    a.add("furnace", cell(HOME / "Furnace_Anim.png", 0, 0, 1, 2), trim=True)
    a.add("anvil", cell(HOME / "Anvil_Anim.png", 0, 0), trim=True)
    pot = sheet(CAMP / "Campfire_Pot_Anim.png")
    wide = pot.width // 5
    box = flat(pot).crop((0, 0, wide, pot.height)).getbbox()
    for n in range(5):
        a.add(f"cooking_pot_{n}", flat(pot).crop((n * wide + box[0], 0, n * wide + box[2], pot.height)))
    for n in range(8):
        a.add(f"campfire_{n}", cell(MOVING / "Campfire_Anim.png", n, 0, 1, 2))
    a.add("plot_tilled", soil((184, 111, 80), (145, 83, 59), (206, 134, 96)))
    a.add("plot_wet", soil((138, 72, 54), (102, 50, 44), (156, 88, 66)))
    hole = soil((184, 111, 80), (145, 83, 59), (206, 134, 96))
    for x, y in [(x, y) for x in range(4, 12) for y in range(5, 11) if (x, y) not in ((4, 5), (11, 5), (4, 10), (11, 10))]:
        hole.putpixel((x, y), (*((74, 40, 40) if y < 9 else (116, 63, 57)), 255))
    a.add("dig_spot", hole)
    a.add("ui_coin", cell(V2 / "Cute_Fantasy_UI/UI/UI_Icons.png", 6, 0))
    a.add("ui_chest", cell(HOME / "Chest_Anim.png", 0, 0))
    cloud = ["....wwww........", "..wwwwwwww.ww...", ".wwwwwwwwwwwww..", "wwwwwwwwwwwwwww.", "wwlwwwwlwwwwwlww", ".llllllllllllll."]
    rain = cloud + ["................", "..b...b...b...b.", ".b...b...b...b..", "................", "...b...b...b....", "..b...b...b....."]
    snow = cloud + ["................", "..s....s....s...", ".sss..sss..sss..", "..s....s....s...", "....s....s......", "...sss..sss.....", "....s....s......"]
    tones = {"w": (226, 234, 244), "l": (139, 155, 180), "b": (84, 180, 244), "s": (255, 255, 255)}
    a.add("ui_rain", centered(drawn(rain, tones), 16, 16))
    a.add("ui_snow", centered(drawn(snow, tones), 16, 16))


def boat():
    save(flat(sheet(MOVING / "Boat_Anim.png")), "Boat.png")


def bridges():
    src = flat(sheet(BASE / "Tiles/Bridge/Bridge_Wood_1.png"))
    src = dry(src)
    out = blank(80, 256)
    paints = [lambda i: i, lambda i: hue(i, 0, 1.0, 0.8), lambda i: hue(i, 8, 0.8, 1.18), lambda i: hue(i, 200, 0.35, 1.0)]
    post = 3
    for look, paint in enumerate(paints):
        art = paint(src)
        top = look * 64
        for x in range(80):
            from_x = post + (x - 20) % 16
            for y in range(13):
                c = art.getpixel((from_x, 10 + y))
                out.putpixel((x, top + 4 + y), c if c[3] else (0, 0, 0, 0))
            out.putpixel((x, top + 24), art.getpixel((from_x, 32)))
            for y in range(20):
                c = art.getpixel((from_x, 41 + y))
                out.putpixel((x, top + 35 + y), c)
    save(out, "Bridge.png")


FALL_FRAMES = 6


def waterfalls():
    for v, names in enumerate([(1, 2), (3, 4)]):
        out = blank(FALL_FRAMES * 64, 128)
        for row, name in enumerate(names):
            src = sheet(BASE / f"Tiles/Waterfall/Waterfall_{name}.png")
            for f in range(FALL_FRAMES):
                art = src.crop((f * 48, 9, f * 48 + 48, 73))
                for x in range(64):
                    from_x = max(0, x - 3) if x < 18 else min(47, x - 13) if x >= 46 else 12 + (x - 18) % 24
                    for y in range(64):
                        bank = x < 14 or x >= 50
                        if not (bank and (y < 15 or y >= 54)):
                            out.putpixel((f * 64 + x, row * 64 + y), art.getpixel((from_x, y)))
        save(out, f"Waterfall_{v}.png")


def beast(name, path, cell_px, rows, wide=None):
    src = dry(flat(sheet(path)))
    wide = wide or cell_px
    cols = src.width // wide
    cells = [[src.crop((c * wide, r * cell_px, (c + 1) * wide, (r + 1) * cell_px)) for c in range(cols)] for r in rows]
    low = max(b[3] for row in cells for c in row if (b := c.getbbox()))
    size = max(cell_px, wide)
    out = blank(cols * size, len(rows) * size)
    for r, row in enumerate(cells):
        for c, im in enumerate(row):
            out.paste(im.crop((0, 0, wide, low)), (c * size + (size - wide) // 2, r * size + size - low))
    save(out, f"Animals/{name}.png")


def animals():
    root = BASE / "Animals"
    beast("Mouse", root / "Mouse/Mouse_01.png", 32, range(3))
    beast("Frog", root / "Frog/Frog_01.png", 32, range(3))
    for name, file in [("Duck", "Duck/Duck_01"), ("Duck_Hat", "Duck/Duck_in_a_hat")]:
        beast(name, root / f"{file}.png", 32, range(10))
    beast("Goose", root / "Goose/Goose_01.png", 32, range(8))
    beast("Swan", root / "Swan/Swan_01.png", 32, range(10))
    beast("Chicken", root / "Chicken/Chicken_01.png", 32, range(8))
    beast("Rooster", root / "Chicken/Rooster.png", 32, range(7))
    beast("Sheep", root / "Sheep/Sheep_01.png", 32, range(12))
    beast("Cow", root / "Cow/Cow_01.png", 32, range(12))
    beast("Pig", root / "Pig/Pig_01.png", 32, range(12))
    beast("Piglet", root / "Pig/Pig_05.png", 32, range(12))
    beast("Reindeer", V2 / "Cute_Fantasy_Christmass/Characters/Reindeer.png", 64, range(2))
    beast("Camel", DESERT / "Animals/Camel/Camel_1.png", 32, (0, 1, 2, 8), wide=48)
    beast("Scarab", DESERT / "Animals/Scarab/Scarab_Brown.png", 16, range(2))
    rows = ["Idle", "LookAround", "Dive", "LookAround_submerged", "Emerge"]
    pool = blank(10 * 32, 5 * 32)
    for r, name in enumerate(rows):
        pool.paste(dry(sheet(next(root.rglob(f"Kapybara_{name}.png")))), (0, r * 32))
    save(pool, "Animals/Capybara.png")
    save(fish_shadow(sheet(BASE / "Tiles/Water/Fish_Animated_Tile.png")), "Animals/Fish.png")


def fish_shadow(im):
    out = blank(im.width, im.height)
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, a = im.getpixel((x, y))
            if g < 130:
                out.putpixel((x, y), (16, 60, 110, 170))
    return out


def folk():
    npc = BASE / "NPCs (Premade)"
    hero = V2.parent / "cf/Hero"
    robe = lambda s, v=1.0: lambda im: hue(im, s, 1.0, v, only=lambda h, sat, val: 190 < h < 330 and sat > 0.25)
    blond = lambda s, sa, v: lambda im: hue(im, s, sa, v, only=lambda h, sat, val: 20 < h < 60 and sat > 0.2)
    same = lambda im: im
    people = {
        "Gideon": (DESERT / "NPC/Desert_Person_2.png", 32, same),
        "Silas": (DESERT / "NPC/Desert_Person_4.png", 32, same),
        "Oak": (npc / "Miner_Mike.png", 64, same),
        "Alaric": (npc / "Lumberjack_Jack.png", 64, same),
        "Gus": (npc / "Fisherman_Fin.png", 64, same),
        "Bob": (npc / "Fisherman_Fin.png", 64, robe(140)),
        "Gaston": (npc / "Bartender_Bruno.png", 64, same),
        "Jasper": (npc / "Bartender_Bruno.png", 64, blond(-14, 1.7, 0.72)),
        "Raven": (V2 / "Cute_Fantasy_Halloween/Witch/Witch.png", 32, same),
        "Rowena": (V2 / "Cute_Fantasy_Halloween/Witch/Witch.png", 32, robe(-110)),
        "Molly": (npc / "Farmer_Buba.png", 64, same),
        "Rosie": (npc / "Farmer_Buba.png", 64, robe(130)),
    }
    for name, (path, size, paint) in people.items():
        art = flat(sheet(path))
        rows = [[art.crop((f * size, r * size, (f + 1) * size, (r + 1) * size)) for f in (0, 1, 3, 4)] for r in range(3)]
        stand(name, [[paint(i) for i in r] for r in rows])
    for name, who, turn in [("William", "Manu", 60), ("Arthur", "Josh", -70)]:
        layers = [sheet(hero / f"{who}_{part}.png") for part in ("Body", "Hands", "Hair")]
        coat = lambda im, t=turn: hue(im, t, 0.9, 0.8, only=lambda h, s, v: 190 < h < 260 and s > 0.3)
        rows = [[coat(stack(*(l.crop((f * 64, r * 64, f * 64 + 64, r * 64 + 64)) for l in layers))) for f in (0, 1, 3, 4)] for r in (0, 2, 1)]
        stand(name, rows)


def stand(name, rows):
    boxes = [im.getbbox() for r in rows for im in r]
    low, left, right = max(b[3] for b in boxes), min(b[0] for b in boxes), max(b[2] for b in boxes)
    mid = (left + right) // 2
    put = lambda im: im.crop((mid - 16, low - 27, mid + 16, low + 1))
    down, side, up = ([put(im) for im in r] for r in rows)
    left_side = [im.transpose(0) for im in side]
    strip = blank(16 * 32, 28)
    for n, im in enumerate(down + up + side + left_side):
        strip.paste(im, (n * 32, 0))
    save(strip, f"Folk/{name}.png")
    faces = blank(3 * 64, 64)
    head = down[0]
    box = head.getbbox()
    top = max(0, box[1] - 1)
    for n in range(3):
        face = blank(16, 16)
        face.alpha_composite(head.crop((8, top, 24, min(28, top + 16))), (0, 0))
        if n == 1:
            for x, y in blush(face):
                face.putpixel((x, y), (246, 129, 135, 255))
        if n == 2:
            face = face.transpose(0)
        faces.paste(face.resize((64, 64), 0), (n * 64, 0))
    save(faces, f"Folk/{name}_Face.png")


def blush(face):
    skin = lambda c: c[3] and c[0] > 170 and 110 < c[1] < 215 and c[2] > 70 and c[0] > c[2] + 30
    eyes = [(x, y) for y in range(6, 15) for x in range(1, 15) if sum(face.getpixel((x, y))[:3]) < 90 and face.getpixel((x, y))[3] and skin(face.getpixel((x - 1, y))) and skin(face.getpixel((x + 1, y)))]
    if not eyes:
        return []
    low = max(y for _, y in eyes)
    return [(x, low + 1) for x in {min(e[0] for e in eyes) - 1, max(e[0] for e in eyes) + 1} if low + 1 < 16 and skin(face.getpixel((x, low + 1)))]


def bake():
    a = Atlas("World", 640)
    for part in (trees, garnish, village, objects):
        part(a)
    a.bake()
    boat()
    bridges()
    waterfalls()
    animals()
    folk()


if __name__ == "__main__":
    bake()
