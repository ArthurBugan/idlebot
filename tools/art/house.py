from atlas import Atlas, drawn, icon, trimmed
from items import CRYSTAL, food, ore, tinted
from pack import BASE, INK, OUT, V2, blank, cut, flat, hue, ramp, sheet, stack
from world import CAMP, DECOR, DESERT, MOVING, OUTDOOR, cell, chunks, notice_board, stall, statue

HOME = BASE / "Buildings/House_Decor"
FARMS = BASE / "Buildings/Buildings/Unique_Buildings"
XMAS = V2 / "Cute_Fantasy_Christmass/Decorations/Decor.png"
SPOOK = V2 / "Cute_Fantasy_Halloween/Decorations/Decorations.png"
DEEP = V2 / "Cute_Fantasy_Dungeons"
PLAIN = BASE / "Icons/No Outline"
WALL_W = 25


def crop(path, x, y, w, h):
    return trimmed(flat(cut(path, x, y, w, h)))


def widened(im, w=WALL_W):
    out, half = blank(w, im.height), im.width // 2
    for x in range(w):
        src = x if x < half else x - (w - im.width) if x >= w - half else half - 1
        out.paste(im.crop((src, 0, src + 1, im.height)), (x, 0))
    return out


def rect(im, x, y, w, h, c):
    for j in range(y, y + h):
        for i in range(x, x + w):
            im.putpixel((i, j), (*c[:3], 255))


def boxed(im, x, y, w, h, body, light):
    rect(im, x, y, w, h, INK)
    rect(im, x + 1, y + 1, w - 2, h - 2, body)
    rect(im, x + 1, y + 1, w - 2, 1, light)


WOODS = ((184, 111, 80), (228, 166, 114), (116, 63, 57))


def curtain(tone, dark, light):
    im = blank(21, 20)
    rect(im, 0, 1, 21, 2, WOODS[2])
    for side in (0, 13):
        for y in range(3, 20):
            for x in range(8):
                shade = (dark, tone, light, tone)[(x + (1 if y > 10 else 0)) % 4]
                edge = y in (3, 19) or x in (0, 7)
                im.putpixel((side + x, y), INK if edge else (*shade, 255))
    rect(im, 8, 3, 5, 2, tone)
    return im


def picture(back, art=None):
    im = blank(20, 18)
    boxed(im, 0, 0, 20, 18, WOODS[0], WOODS[1])
    rect(im, 2, 2, 16, 14, INK)
    rect(im, 3, 3, 14, 12, back)
    if art is not None:
        art = trimmed(art)
        if art.width > 14 or art.height > 12:
            mid = ((art.width - 14) // 2 if art.width > 14 else 0, (art.height - 12) // 2 if art.height > 12 else 0)
            art = art.crop((mid[0], mid[1], min(art.width, mid[0] + 14), min(art.height, mid[1] + 12)))
        im.alpha_composite(art, (3 + (14 - art.width) // 2, 3 + (12 - art.height) // 2))
    return im


def book_pile(top=None):
    im = blank(16, 22)
    for i, (c, l) in enumerate([((158, 40, 53), (228, 59, 68)), ((38, 92, 160), (84, 150, 220)), ((62, 137, 72), (99, 199, 77))]):
        x, y = (i * 2) % 3, 17 - i * 5
        boxed(im, x, y, 13, 5, c, l)
        rect(im, x + 10, y + 1, 2, 3, (249, 230, 207))
    if top is not None:
        im.alpha_composite(top, (3, 7 - top.height if top.height <= 7 else 0))
    return trimmed(im)


def press():
    im = blank(26, 32)
    for x in (1, 21):
        boxed(im, x, 2, 4, 28, WOODS[0], WOODS[1])
    boxed(im, 0, 0, 26, 6, WOODS[0], WOODS[1])
    boxed(im, 11, 5, 4, 8, (139, 155, 180), (192, 203, 220))
    boxed(im, 5, 12, 16, 4, WOODS[2], WOODS[0])
    boxed(im, 6, 15, 14, 9, (254, 200, 70), (255, 236, 150))
    rect(im, 9, 18, 2, 2, (222, 150, 40))
    rect(im, 15, 19, 2, 2, (222, 150, 40))
    boxed(im, 0, 23, 26, 6, WOODS[0], WOODS[1])
    for x in (2, 20):
        boxed(im, x, 28, 4, 4, WOODS[2], WOODS[0])
    return im


def churn():
    keg = trimmed(cell(OUTDOOR / "barrels.png", 3, 0, 1, 2))
    im = blank(keg.width, keg.height + 11)
    im.paste(keg, (0, 11))
    mid = keg.width // 2
    boxed(im, mid - 2, 0, 4, 15, WOODS[1], (249, 230, 207))
    boxed(im, mid - 4, 2, 8, 4, WOODS[0], WOODS[1])
    return im


def loom():
    im = blank(28, 32)
    for x in (0, 24):
        boxed(im, x, 0, 4, 31, WOODS[0], WOODS[1])
    for y in (1, 23):
        boxed(im, 0, y, 28, 5, WOODS[0], WOODS[1])
    for x in range(5, 23):
        for y in range(6, 23):
            thread = (249, 230, 207) if x % 2 else (214, 190, 168)
            cloth = [(56, 152, 178), (43, 110, 150), (228, 59, 68), (249, 230, 207)][(y // 2) % 4]
            im.putpixel((x, y), (*(cloth if y > 13 else thread), 255))
    boxed(im, 4, 12, 20, 3, WOODS[2], WOODS[0])
    return im


def alchemy():
    table = trimmed(flat(cut(HOME / "Tables.png", 64, 64, 48, 64)))
    im = blank(table.width, table.height + 8)
    im.paste(table, (0, 8))
    deco = HOME / "Placeable_Decoration.png"
    for (x, y), at in [((0, 1), (1, 0)), ((2, 2), (11, 0)), ((4, 1), (20, 0)), ((1, 1), (6, 8)), ((6, 3), (17, 9))]:
        im.alpha_composite(flat(cut(deco, x * 16 + 2, y * 16, 12, 16)), (at[0], at[1]))
    return trimmed(im)


def mill():
    src = flat(sheet(FARMS / "Windmill/Windmill.png"))
    body, sail = src.crop((0, 0, 64, 112)), src.crop((64, 0, 128, 112))
    body.alpha_composite(sail)
    return trimmed(body)


def glasshouse(name):
    src = sheet(FARMS / f"Greenhouse/GreenHouse_{name}.png")
    out = src.crop((192, 0, 288, 128))
    out.alpha_composite(src.crop((0, 0, 96, 128)))
    for x in range(18, 78, 9):
        for y in (62, 78, 94):
            plant = trimmed(flat(cut(BASE / "Crops/Crops.png", 64, (y // 16 % 3) * 32, 16, 32)))
            out.alpha_composite(plant, (x, y - plant.height // 2))
    out.alpha_composite(src.crop((96, 0, 192, 128)))
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            px[x, y] = (r, g, b, 255) if a > 90 else (0, 0, 0, 0)
    return max(chunks(out), key=lambda c: c.width)


def treasure():
    shelf = crop(HOME / "BookShelves.png", 0, 72, 32, 40)
    im = shelf.copy()
    ores = OUTDOOR / "Ores.png"
    for n, (x, y) in enumerate([(3, 3), (10, 3), (17, 3), (3, 11), (10, 11), (17, 11)]):
        gem = trimmed(cell(ores, 3, [2, 3, 4, 6, 7, 5][n]))
        im.alpha_composite(gem, (x, y))
    gold = chunks(cut(DEEP / "Objects/Gold_Piles.png", 0, 0, 27, 24))[0]
    im.alpha_composite(gold.crop((0, max(0, gold.height - 12), gold.width, gold.height)), (3, 20))
    return im


def barrel_pile():
    keg = trimmed(cell(OUTDOOR / "barrels.png", 4, 0, 1, 2))
    im = blank(keg.width * 3 + 2, keg.height * 2 - 4)
    for x in (0, keg.width + 1, 2 * keg.width + 2):
        im.alpha_composite(keg, (x, im.height - keg.height))
    for x in (keg.width // 2, keg.width // 2 + keg.width + 1):
        im.alpha_composite(keg, (x, 0))
    return im


def hero_statue():
    parts = [sheet(OUT / f"Hero/{n}.png").crop((0, 0, 64, 64)) for n in ("Josh_Body", "Josh_Hands", "Plate_Boots", "Plate_Legs", "Plate_Chest", "Plate_Helmet")]
    gold = [(120, 72, 20), (190, 120, 30), (240, 180, 50), (255, 226, 120), (255, 246, 190)]
    figure = trimmed(tinted(stack(*parts), gold))
    im = blank(34, figure.height + 14)
    boxed(im, 0, im.height - 8, 34, 8, (90, 105, 136), (139, 155, 180))
    boxed(im, 4, im.height - 16, 26, 9, (139, 155, 180), (192, 203, 220))
    im.alpha_composite(figure, ((34 - figure.width) // 2, 0))
    return im


def worksite():
    im = blank(56, 34)
    logs = trimmed(cell(DECOR, 0, 23, 2, 2))
    crate = crop(HOME / "Indoor_Decor.png", 64, 0, 16, 16)
    sign = crop(HOME / "Indoor_Decor.png", 48, 0, 16, 16)
    im.alpha_composite(logs, (0, 34 - logs.height))
    im.alpha_composite(crate, (22, 34 - crate.height))
    im.alpha_composite(crate, (40, 34 - crate.height))
    im.alpha_composite(crate, (31, 34 - crate.height * 2 + 3))
    im.alpha_composite(sign, (4, 0))
    return trimmed(im)


def window(shape, frame):
    im = blank(15, 18)
    dark, mid, light = frame
    boxed(im, 0, 0, 15, 18, mid, light)
    rect(im, 2, 2, 11, 14, INK)
    for y in range(3, 15):
        for x in range(3, 12):
            shine = (x + y) % 9 < 2
            im.putpixel((x, y), (190, 240, 255, 255) if shine else (64, 190, 246, 255) if y < 8 else (0, 160, 236, 255))
    if shape != 2:
        rect(im, 3, 8, 9, 1, dark)
        rect(im, 3, 7, 9, 1, mid)
    if shape != 1:
        rect(im, 7, 3, 1, 12, dark)
    if shape == 1:
        for x in range(1, 14):
            im.putpixel((x, 15), (*light, 255))
            im.putpixel((x, 16), (*mid, 255))
    for x, y in ((0, 0), (14, 0), (0, 17), (14, 17)):
        im.putpixel((x, y), (0, 0, 0, 0))
    return im


def wood_sorts(path, y, h, w=16):
    return [crop(path, n * w, y, w, h) for n in range(6)]


def pieces():
    other, beds, chairs = HOME / "Furniture_Other.png", HOME / "Beds.png", HOME / "Chairs.png"
    kitchen, cooker, bath = HOME / "Kitchen.png", HOME / "Kitchen_Furniture.png", HOME / "Bathroom_Furniture.png"
    deco, indoor, shelves = HOME / "Placeable_Decoration.png", HOME / "Indoor_Decor.png", HOME / "BookShelves.png"
    kegs, posts, signs = OUTDOOR / "barrels.png", OUTDOOR / "Lanter_Posts.png", OUTDOOR / "Signs.png"
    plants, tables = HOME / "House_Plants.png", HOME / "Tables.png"
    tools, foods, stuff = PLAIN / "Tool_Icons_NO_Outline.png", PLAIN / "Food_Icons_NO_Outline.png", PLAIN / "Resources_Icons_NO_Outline.png"
    candle = lambda n: trimmed(cell(deco, n % 5, 6 + n // 5))
    blade = lambda n: cell(tools, n, 0)
    crossed = lambda a, b: stack(a, b.transpose(0))
    farm = lambda kind, w, h, *names: [crop(FARMS / kind / f"{kind}_{n}.png", 0, 0, w, h) for n in names]
    paints = ("Base_Red", "Green_Blue", "Base_Black")
    frames = [(WOODS[2], WOODS[0], WOODS[1]), ((74, 40, 40), (116, 63, 57), (145, 83, 59)), ((139, 155, 180), (222, 230, 240), (255, 255, 255)), ((38, 92, 66), (62, 137, 72), (99, 199, 77))]
    doors = [(0, 0), (1, 0), (2, 0), (3, 0), (5, 0), (0, 1), (1, 3), (1, 5), (1, 7), (1, 9), (1, 11), (3, 6)]
    return {
        "bed": [crop(beds, 32, 32 * n, 16, 32) for n in range(6)],
        "bed_double": [crop(beds, 0, 32 * n, 32, 32) for n in range(6)],
        "StorageChest": [trimmed(cell(HOME / "Chest_Anim.png", 0, 0))],
        "table": [crop(tables, 64, 64 * n, 48, 64) for n in range(14)],
        "table_long": [crop(tables, 0, 64 * n, 64, 64) for n in range(14)],
        "desk": wood_sorts(other, 28, 20, 32),
        "chair": [crop(chairs, 16 + 64 * w, 32 * s, 16, 32) for s in range(4) for w in range(3)] + [crop(chairs, 176, 32 * n, 16, 32) for n in range(5, 14, 2)],
        "stool": [crop(chairs, 160, 32 * n, 16, 32) for n in range(4, 13, 2)],
        "bookshelf": [crop(shelves, *r, 32, 32) for r in [(16, 0), (16, 32), (64, 0), (64, 32), (112, 0)]],
        "wardrobe": wood_sorts(other, 48, 32),
        "wardrobe_big": wood_sorts(other, 80, 32, 32),
        "dresser": wood_sorts(other, 188, 20, 32),
        "nightstand": wood_sorts(other, 0, 16),
        "fireplace": [crop(MOVING / "Fireplace_Anim.png", 0, 0, 32, 48), crop(MOVING / "Fireplace_Anim.png", 0, 48, 32, 48), crop(HOME / "Fireplaces.png", 64, 0, 16, 48)],
        "counter": [widened(crop(kitchen, 16 + 128 * n, 280, 16, 32)) for n in range(8)],
        "drawers": [widened(crop(kitchen, 16 + 128 * n, 152, 16, 32)) for n in range(8)],
        "sink": [widened(crop(cooker, 16 * n, 40, 16, 24)) for n in range(7)],
        "stove": [crop(cooker, 16 * n, 11, 16, 21) for n in (1, 3, 0, 2)],
        "fridge": [crop(cooker, 16 * n, 64, 16, 32) for n in range(4)],
        "bathtub": [crop(bath, 32, 72, 32, 24), crop(bath, 96, 72, 32, 24), crop(bath, 0, 72, 32, 24), crop(bath, 16, 104, 16, 40)],
        "toilet": [crop(bath, 16, 144, 16, 32), crop(bath, 0, 144, 16, 32), crop(bath, 48, 144, 16, 32)],
        "washbasin": [crop(bath, 0, 8, 16, 24), crop(bath, 16, 8, 16, 24)] + [crop(bath, 32 * n, 40, 32, 24) for n in range(3)],
        "towel_rack": [crop(bath, 16 * n, 352, 16, 14) for n in range(6)],
        "plant": [crop(plants, 16 * n if n < 8 else 136, 128 * p, 16 if n < 8 else 32, 32) for p in (0, 1) for n in range(9)] + [crop(indoor, 32, 100, 16, 32), crop(indoor, 64, 112, 16, 18)],
        "lamp_tall": [crop(HOME / "Standing_Lamps.png", 32 * n, 0, 16, 32) for n in range(5)],
        "lamp_small": [crop(HOME / "Standing_Lamps.png", 32 * n, 192, 16, 32) for n in range(5)] + [crop(OUTDOOR / "Lantern.png", 0, 0, 16, 16)],
        "candles": [candle(n) for n in range(10)],
        "picture": [
            picture((99, 199, 77), flat(cut(indoor, 49, 34, 14, 7))),
            picture((99, 155, 255), cell(foods, 0, 8)),
            picture((249, 230, 207), cell(foods, 4, 3)),
            picture((44, 90, 160), cell(foods, 4, 2)),
            picture((58, 44, 80), cell(stuff, 1, 3)),
            picture((158, 40, 53), blade(4)),
            picture((62, 137, 72), cell(foods, 4, 1)),
        ],
        "wall_clock": [trimmed(cell(HOME / "Clocks.png", 2 + n % 4, n // 4)) for n in range(8)],
        "wall_mirror": [crop(bath, x, 224 + 32 * w, 16, 32) for w in range(4) for x in (0, 32)],
        "wall_weapons": [trimmed(crossed(blade(4), blade(4))), trimmed(crossed(blade(4), blade(3))), trimmed(crossed(blade(0), blade(0))), trimmed(crossed(blade(2), blade(3)))],
        "curtain": [curtain(*c) for c in [((172, 50, 50), (120, 30, 42), (228, 89, 88)), ((56, 152, 178), (43, 110, 150), (110, 200, 220)), ((90, 170, 110), (60, 120, 90), (140, 210, 140)), ((226, 150, 155), (190, 100, 112), (250, 200, 200)), ((215, 184, 104), (190, 140, 54), (240, 220, 150)), ((236, 232, 240), (180, 190, 210), (255, 255, 255))]],
        "books": [book_pile(), book_pile(trimmed(cell(deco, 5, 3))), trimmed(cell(deco, 6, 3))],
        "violin": [crop(other, 34, 320, 14, 32), crop(other, 49, 320, 14, 32)],
        "gift": [trimmed(cell(XMAS, x, y)) for y in range(1, 5) for x in (1, 3)] + [],
        "pumpkin": [trimmed(cell(SPOOK, 0, 1)), trimmed(cell(SPOOK, 1, 1)), crop(SPOOK, 32, 10, 16, 22), trimmed(cell(SPOOK, 6, 6))],
        "utensils": [crop(cooker, 66, 72, 28, 20), crop(cooker, 95, 72, 17, 20)],
        "street_lamp": [crop(posts, 32, 0, 16, 48), crop(posts, 32, 144, 16, 48), crop(posts, 64, 288, 32, 48), crop(posts, 64, 432, 32, 48)],
        "well": [trimmed(flat(sheet(OUTDOOR / "Well.png")))],
        "bench": [crop(OUTDOOR / "Benches.png", 32, 0, 32, 32), crop(OUTDOOR / "Benches.png", 0, 0, 32, 32)],
        "log_seat": [crop(OUTDOOR / "Camp_Decor.png", 0, 0, 16, 16), crop(OUTDOOR / "Camp_Decor.png", 16, 0, 16, 16)],
        "stall": [stall(n) for n in (2, 3, 0, 1)],
        "scarecrow": [crop(OUTDOOR / "Scarecrows.png", 32 * n, 0, 32, 32) for n in range(5)] + [crop(SPOOK, 0, 40, 32, 40), crop(SPOOK, 0, 88, 32, 40)],
        "snowman": [crop(XMAS, 64, 48, 32, 32), crop(XMAS, 96, 48, 32, 32)],
        "hay": [crop(OUTDOOR / "Hay_Bales.png", 0, 0, 16, 16), crop(OUTDOOR / "Hay_Bales.png", 16, 0, 32, 16)],
        "barrel": [trimmed(cell(kegs, n, 0, 1, 2)) for n in (4, 3, 1, 0, 2)],
        "barrel_pile": [barrel_pile()],
        "flower_barrel": [trimmed(cell(kegs, n, 2, 1, 2)) for n in range(6)],
        "planter": [crop(HOME / "Planters.png", 0, y, 32, 16) for y in (48, 64, 80)] + [crop(HOME / "Planters.png", 80, y, 32, 21) for y in (12, 44, 76)],
        "water_trough": [crop(OUTDOOR / "Water_Troughs.png", 16, 0, 32, 14)],
        "ore_cart": [crop(OUTDOOR / "Minecrats.png", 15, 32 * n, 17, 32) for n in (1, 2, 3, 4, 5, 7, 8)],
        "signpost": [crop(signs, 0, 17, 16, 31), crop(signs, 16, 17, 16, 31), crop(signs, 48, 17, 16, 31), crop(signs, 0, 144, 32, 48)],
        "tent": [crop(BASE / "Buildings/Buildings/Tent/Tent_Small.png", 0, 0, 48, 96)] + [crop(CAMP / "Military_Tents.png", 0, 96 * n, 80, 96) for n in range(1, 5)],
        "bower": [chunks(cut(BASE / "Crops/Grapes_Bower.png", 0, 80 * r, 192, 80))[c] for r, c in ((0, 0), (1, 0), (1, 1))],
        "cauldron": [crop(SPOOK, 0, 136, 16, 24), crop(SPOOK, 16, 136, 16, 24)],
        "beehive": [crop(BASE / "Animals/Bee/Bee_Nest.png", 16, 20, 16, 28)],
        "butter_churn": [churn()],
        "cheese_press": [press()],
        "jam_maker": [hue(crop(CAMP / "Campfire_Pot_Anim.png", 0, 0, 48, 48), 0, 1, 1)],
        "loom": [loom()],
        "alchemy_table": [alchemy()],
        "mill": [mill()],
        "coop": farm("Coop", 80, 128, *paints),
        "barn": farm("Barn", 128, 144, *paints),
        "stable": farm("Shed", 96, 112, *paints),
        "silo": [trimmed(flat(sheet(FARMS / "Silo/Silo.png")))],
        "greenhouse": [glasshouse(n) for n in ("Green", "Metal", "Wood")],
        "clock": [crop(HOME / "Clocks.png", 0, 0, 16, 32), crop(HOME / "Clocks.png", 16, 0, 16, 32)],
        "piano": [crop(other, 0, 320, 32, 32), crop(other, 66, 328, 30, 24)],
        "mirror": [crop(bath, 0, 198, 16, 26), crop(bath, 16, 198, 16, 26)],
        "sword_rack": [crop(CAMP / "Weapon_Stands.png", 32 * n, 0, 32, 32) for n in (1, 0, 2, 3)],
        "winter_tree": [crop(XMAS, 64, 0, 32, 48), crop(XMAS, 96, 0, 32, 48)],
        "armor_stand": [crop(CAMP / "Target_Dummys.png", 0, 0, 32, 48), crop(CAMP / "Target_Dummys.png", 32, 0, 32, 48)],
        "winged_statue": [statue()],
        "treasure_shelf": [treasure()],
        "armchair": [crop(chairs, 16, 32 * n, 16, 32) for n in range(4, 14)],
        "sofa": [crop(chairs, 80, 32 * n, 32, 32) for n in range(4, 14)],
        "cat_tower": [crop(HOME / "Golden_Jeweled_Chest_Anim.png", 0, 16 * n, 16, 16) for n in range(5)],
        "phone_booth": [trimmed(flat(sheet(DESERT / "Temple/Desert_Obelisk_1.png")))],
        "moai": [chunks(cut(DEEP / "Objects/Gold_Piles.png", 27, 0, 37, 30))[0]],
        "fountain": [crop(OUTDOOR / "Fountain.png", 0, 32, 32, 48)],
        "door": [crop(HOME / "Doors.png", 32 * x, 32 * y, 16, 32) for x, y in doors],
        "window": [window(s, f) for f in frames for s in range(3)],
        "rug_small": [crop(HOME / "Carpets.png", 32, 48 + 80 * n, 32, 32) for n in range(8)],
        "pillar": [crop(DEEP / "Dungeon_1/Dungeon_1_Pillars.png", 0, 0, 16, 48)],
        "ruin_rubble": [crop(DEEP / "Dungeon_1/Dungeon_1_Pillars.png", 16, 0, 16, 48)],
        "old_chest": [trimmed(cell(HOME / "Golden_Chest_Anim.png", n, 0)) for n in (0, 5)],
        "village_quests": [notice_board()],
        "village_market": [stall(0)],
        "village_well": [trimmed(flat(sheet(OUTDOOR / "Well.png")))],
        "village_light": [crop(posts, 32, 96, 16, 48)],
        "village_barrel": [trimmed(cell(kegs, 0, 0, 1, 2))],
        "village_sign": [crop(signs, 64, 17, 16, 31)],
        "shrine": [trimmed(flat(sheet(DESERT / "Temple/Desert_Obelisk_2.png")))],
        "depth_stairs": [trimmed(flat(sheet(BASE / "Tiles/Cliff/Stone_Cliff_1_Cave_Entrance.png")))],
        "worksite": [worksite()],
        "work_forge": [crop(HOME / "Furnaces.png", 16, 0, 16, 32)],
        "work_market": [stall(3)],
        "work_greenhouse": [glasshouse("Wood")],
        "work_wall": [crop(CAMP / "Lookout_Towers.png", 88, 0, 56, 128)],
        "work_monument": [hero_statue()],
        "lamp": [flat(cut(OUTDOOR / "Big_Torch_Anim.png", 16 * n, 0, 16, 48)) for n in range(8)],
        "village_fire": [cell(MOVING / "Campfire_Anim.png", n, 0, 1, 2) for n in range(8)],
    }


FLOORS = {
    "floor_plank": [(0, 0, 32), (32, 0, 32), (64, 0, 32), (64, 32, 32)],
    "floor_board": [(0, 32, 32), (32, 32, 32), (0, 96, 32), (32, 96, 32), (64, 96, 32)],
    "floor_tile": [(0, 64, 32), (64, 64, 32)],
    "floor_diamond": [(96, 0, 32), (96, 32, 32), (32, 64, 32), (96, 64, 32), (96, 96, 32)],
}


def bake():
    import world

    a = Atlas("House", 640)
    for key, looks in pieces().items():
        for n, im in enumerate(looks):
            a.add(f"{key}/{n}", im)
    a.add("village_bench/0", world.bench())
    tiles = BASE / "Buildings/Houses_Interiors/Wood_Floor_Tiles.png"
    for key, spots in FLOORS.items():
        for n, (x, y, s) in enumerate(spots):
            im = cut(tiles, x, y, s, s)
            if key == "floor_board" and n == 4:
                im.paste(im.crop((0, 0, 32, 16)).transpose(0), (0, 16))
            a.add(f"{key}/{n}", im)
    for n, kind in enumerate(("Brick", "Stone")):
        a.add(f"floor_brick/{n}", sheet(tiles.parent / f"{kind}_Wall_Fillers.png"))
    ores = OUTDOOR / "Ores.png"
    rows = {"FieldAmber": 5, "ForestEmerald": 3, "DesertGlass": 2, "JungleRuby": 6, "EternalSapphire": 4}
    for relic, (_x, _y, tones) in CRYSTAL.items():
        im = cell(ores, 4, rows.get(relic, 0))
        a.add(f"crystal/{relic}", trimmed(tinted(im, tones) if tones else im))
    a.bake()


if __name__ == "__main__":
    bake()
