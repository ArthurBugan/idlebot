from atlas import Atlas, drawn, icon
from pack import BASE, OUT, V2, blank, cut, flat, hue, sheet

ICONS = BASE / "Icons/Outline"
CELL = 16
METAL = [
    [(64, 40, 24), (118, 78, 44), (164, 116, 70), (204, 160, 110)],
    [(90, 40, 24), (168, 84, 44), (220, 128, 70), (250, 186, 120)],
    [(52, 58, 72), (104, 114, 132), (160, 170, 186), (214, 222, 232)],
    [(110, 70, 10), (200, 140, 20), (250, 200, 60), (255, 240, 150)],
    [(86, 104, 124), (150, 176, 198), (206, 226, 240), (246, 252, 255)],
    [(70, 10, 20), (140, 24, 36), (206, 46, 56), (250, 110, 110)],
    [(24, 70, 110), (60, 140, 196), (130, 206, 240), (220, 248, 255)],
    [(24, 16, 40), (58, 40, 90), (100, 74, 146), (156, 126, 200)],
    [(120, 50, 110), (200, 96, 180), (244, 150, 220), (255, 214, 244)],
    [(12, 8, 20), (36, 26, 52), (70, 52, 98), (120, 96, 160)],
]
GREY = {"d": (58, 68, 102), "m": (90, 105, 136), "l": (139, 155, 180), "w": (192, 203, 220)}
WOOD = {"b": (116, 63, 57), "o": (184, 111, 80), "y": (228, 166, 114)}


def food(x, y):
    return cut(ICONS / "Food_Icons_Outline.png", x * CELL, y * CELL, CELL, CELL)


def ore(x, y):
    return cut(ICONS / "Resources_Icons_Outline.png", x * CELL, y * CELL, CELL, CELL)


def tool(x):
    return cut(ICONS / "Tool_Icons_Outline.png", x * CELL, 0, CELL, CELL)


def flask(x, y):
    return icon(flat(cut(BASE / "Buildings/House_Decor/Placeable_Decoration.png", x * CELL, y * CELL, CELL, CELL)))


def dry(im):
    out = im.copy()
    px = out.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, a = px[x, y]
            if a and b > 150 and b > r + 90 or b > 90 and r < 20:
                px[x, y] = (0, 0, 0, 0)
    return out


def is_rim(c):
    return c[:3] == (249, 230, 207)


def tinted(im, tones, only=lambda c: True):
    out = im.copy()
    px = out.load()
    for y in range(im.height):
        for x in range(im.width):
            c = px[x, y]
            lum = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
            if c[3] and lum > 24 and not is_rim(c) and only(c):
                px[x, y] = (*tones[min(int(lum / 255 * len(tones) * 1.12), len(tones) - 1)], 255)
    return out


def steel(c):
    return c[2] >= c[0] and max(c[:3]) - min(c[:3]) < 60


def bark(c):
    return c[0] > c[2] + 20


def recolored(im, shift, sat=1.0, val=1.0):
    out = hue(im, shift, sat, val)
    src, px = im.load(), out.load()
    for y in range(im.height):
        for x in range(im.width):
            if is_rim(src[x, y]):
                px[x, y] = src[x, y]
    return out


SICKLE = ["...wwwww....", "..wlllllww..", ".wl.....mlw.", ".........mlw", "..........ml", "..........ml", ".........mld", "........mld.", "......mldd..", ".....bo.....", "...bbo......", "..bbo.......", ".bbo........", ".bo........."]
CHEST = ["ll........ll", "mll......llm", "dmllwwwwllmd", "dmmlllllmmmd", ".dmllwwlmmd.", ".dmlllllmmd.", ".dmmlwlmmmd.", ".ddmlllmmdd.", ".dlldddllmd.", ".dmllllmmmd.", "..dddddddd.."]
LEGS = ["..llllllll..", "..dmwmmwmd..", "..lllmmlll..", "..mllddllm..", "..mll..llm..", "..mll..llm..", "..dwm..mwd..", "..mll..llm..", "..mlm..mlm..", "..dmm..mmd..", "..ddd..ddd.."]
BOOTS = ["..ww....ww..", "..ll....ll..", "..lm....lm..", "..lm....lm..", "..lm....lm..", ".wlm...wlm..", "wllmm.wllmm.", "lllmmdlllmmd", "dddddddddddd"]
AMULET = ["y..........y", "o..........o", ".y........y.", "..o......o..", "...yo..oy...", ".....yy.....", "....rRRr....", "...rRwRRr...", "...rRRRRr...", "...rrRRrr...", "....rrrr....", ".....rr....."]
BREAD = ["....yyyyy...", "..yyoyyoyyy.", ".yyoyyoyyoyo", "yyoyyoyyoyob", "yyyyyyyyyoob", "yooyyyoooobb", ".oooooooobb.", "..bbbbbbbb.."]
CAKE = ["......r.....", ".....rRr....", "...wwwwww...", ".wwwwwwwwww.", "wwrwwwwrwwww", "wwwwwrwwwwww", "yywyywwyywyy", "yyyyyyyyyyyy", "rrrrrrrrrrrr", "yyyyyyyyyyyy", ".oooooooooo."]
BOWL = ["..aabbaaca..", ".acaabbaaba.", "abaacaabaaca", "oooooooooooo", "oyooooooooob", ".oyooooooob.", "..ooooooob..", "...bbbbbb..."]
SUSHI = ["..kkkkk.....", ".kwwwwwk....", "kwwrrwwwk...", "kwrRrwwwkkk.", "kwwrrwwwwwwk", ".kwwwwwwggwk", "..kkkkwwgGwk", "...kwwwwggwk", "...kwwwwwwk.", "....kkkkkk.."]
TART = ["...yyyyyy...", ".yyrRrrRryy.", "yyrrRrRrrryy", "yRrrrrrrRrry", "yrrRrrRrrrRy", "oyrrrRrrrryo", "ooyyrrrryyoo", ".booyyyyoob.", "..bboooobb.."]
PLATE = ["...rrr.rrr..", "..rRRrrRRrg.", ".grRwRrRwRrg", ".gGrrrGrrrg.", "wwwwwwwwwwww", ".lwwwwwwwwl.", "..llllllll.."]
SKEWER = ["..........b.", ".......rr.b.", "......rRRb..", ".....wrRbr..", "....wwobr...", "..rrwob.....", ".rRRrb......", ".rRrbr......", "..rbr.......", "..b.........", ".b.........."]
OMELETTE = ["...yyyyyy...", ".yyYYYYYyyy.", "yyYYrYYgYYyy", "yYYgYYYYrYyo", "yyYYYrYYYyyo", ".oyyyyyyyoo.", "...oooooo..."]
FEAST = [".....rrrr...", "...rrRRRRr..", "..rRRwRRRrr.", ".grRRRRRRrrw", "gGrrRRRrrgww", "GgGrrrrrgGg.", "yyyyyyyyyyyy", ".oyyyyyyyyo.", "..oooooooo.."]
BUTTER = ["....wwwwww..", "..wwyyyyyyww", ".wyyyyyyyyyo", "wwwwwwwwwyoo", "wyyyyyyywyoo", "wyyyyyyywyo.", "wyyyyyyywo..", "oooooooooo.."]
ROPE = ["...yyoyyo...", ".yo......oy.", "yo.yyoyyo.oo", "o.yo....oy.o", "y.o......o.y", "y.y......y.o", "o.oy....yo.y", "oo.oyyoyy.oy", ".yo......oyo", "...oyyoyyo.y", "..........yo", ".........oy."]
ARROW = [".........lww", "........lwww", ".........mwl", "........o.d.", ".......o....", "......o.....", ".....o......", "....o.......", "r..o........", "rRo.........", "RRr.........", ".rRrr......."]
CLOTH = ["..rrrrrrrr..", ".rRRRRRRRRr.", "rRRwRRRwRRRr", "rRRRRRRRRRrr", "rrrrrrrrrrRr", "rRRRRRRRRrRr", "rRwRRRwRRrrr", "rRRRRRRRRr..", ".rrrrrrrr..."]
WOOL = ["....www.....", "..wwwwwww...", ".wwwlwwwwww.", "wwlwwwwwlwww", "wwwwwlwwwwwl", "wlwwwwwwwwll", "wwwwlwwlwwl.", ".lwwwwwwll..", "...llllll..."]
WORM = ["....rr......", "...rRRr..rr.", "..rRr.r.rRRr", "..rR....rRrr", "..rRr..rRr..", "...rRrrRr...", "....rRRr....", ".....rr....."]
SCROLL = [".yyyyyyyyyy.", "oyyyyyyyyyyo", "bobbbbbbbbob", ".yyyyyyyyyy.", ".ybbbybbbyy.", ".yyyyyyyyyy.", ".ybbybbbyyy.", ".yyyyyyyyyy.", "bobbbbbbbbob", "oyyyyyyyyyyo", ".oooooooooo."]
GEAR = ["....llll....", ".ll.lwwl.ll.", ".lwwllllwwl.", "..wlmmmmlw..", "lllm....mlll", "lwlm....mlwl", "lwlm....mlmm", "lllm....mlmm", "..mlmmmmlm..", ".lmmllllmmm.", ".ll.lmml.mm.", "....mmmm...."]
BAND = ["...wwwwww...", "..wwllllww..", ".wwl.dd.lww.", ".wl.dwwd.lw.", ".wl.dwwd.lww", ".wwl.dd.lwww", "..wwllllwlww", "...wwwwww.lw", "........wwww", ".........lll"]
PLANK = [".........oo.", "......ooyyyo", "...ooyyyyoob", "oooyyyoobb..", "oyyyoobb.oo.", "bobbb.ooyyyo", "...ooyyyyoob", "oooyyyoobb..", "oyyyoobb....", "bbbb........"]
RED = {"r": (158, 40, 53), "R": (228, 59, 68), "w": (255, 236, 220)}
CREAM = {"w": (255, 252, 240), "l": (208, 216, 226), "d": (139, 155, 180)}


def dish(a, b, c):
    art = drawn(BOWL, {"a": a, "b": b, "c": c, "o": WOOD["o"], "y": WOOD["y"]})
    for x, y in [(11, 4), (10, 5), (9, 6), (3, 7), (4, 7), (5, 7), (6, 7), (7, 7), (8, 7)]:
        art.putpixel((x, y), (*WOOD["b"], 255))
    return icon(art, ink=True)


CROPS = {
    "Wheat": (1, (0, 3), (1, 3)),
    "Carrot": (5, (2, 4), (3, 4)),
    "Potato": (33, (0, 10), (1, 10)),
    "Onion": (39, (2, 9), (3, 9)),
    "Cabbage": (15, (2, 5), (3, 5)),
    "Strawberry": (35, (0, 11), (1, 11)),
    "Tomato": (3, (0, 4), (1, 4)),
    "Corn": (9, (0, 7), (1, 7)),
    "Pumpkin": (11, (0, 6), (1, 6)),
    "Beetroot": (37, (2, 8), (3, 8)),
    "Sunflower": (29, (0, 8), (1, 8)),
}


def stage(row, n):
    return flat(cut(BASE / "Crops/Crops.png", (n + 1) * CELL, (row - 1) * CELL, CELL, CELL * 2))


def crops(a):
    for name, (row, fruit, jar) in CROPS.items():
        for n in range(1, 5):
            a.add(f"crop_{name}_{n}", stage(row, n))
        a.add(f"item_{name}", food(*fruit))
        a.add(f"item_{name} Seeds", food(*jar))
    pale = lambda im: hue(im, 28, 0.55, 1.0)
    glow = lambda im: hue(im, 60, 1.1, 1.15, only=lambda h, s, v: s > 0.25)
    for n in range(1, 5):
        a.add(f"crop_Rice_{n}", pale(stage(1, n)))
        a.add(f"crop_RareHerb_{n}", glow(stage(41, n)))
        bush = blank(CELL, CELL * 2)
        if n == 1:
            bush = stage(35, 1)
        elif n == 2:
            bush = stage(35, 2)
        else:
            art = flat(cut(BASE / "Crops/Berries.png", 32, (3 if n == 3 else 1) * CELL, CELL, CELL))
            if n == 3:
                art = hue(art, -150, 1, 0.9, only=lambda h, s, v: 240 < h < 330)
            bush.paste(art, (0, CELL))
        a.add(f"crop_Blueberry_{n}", bush)
    a.add("item_Rice", recolored(food(0, 3), 12, 0.35, 1.0))
    a.add("item_Rice Seeds", recolored(food(1, 9), 0, 0.5, 1.05))
    a.add("item_Blueberry", recolored(food(5, 8), -50))
    a.add("item_Blueberry Seeds", food(1, 5))
    a.add("item_RareHerb", recolored(food(2, 10), 60, 1.1, 1.1))
    a.add("item_RareHerb Seeds", food(3, 10))


FISH = {
    "Carp": [(92, 58, 34), (150, 98, 54), (204, 146, 84), (240, 204, 150)],
    "Perch": [(38, 72, 40), (74, 122, 58), (134, 172, 74), (222, 232, 140)],
    "Chub": [(58, 68, 102), (104, 118, 150), (156, 170, 196), (222, 230, 240)],
    "Sunfish": [(150, 62, 20), (224, 116, 32), (252, 176, 60), (255, 232, 150)],
    "Large Mouth Bass": [(34, 54, 34), (74, 92, 46), (122, 134, 74), (206, 210, 150)],
    "Pike Fish": [(24, 60, 54), (40, 104, 84), (88, 152, 104), (196, 224, 160)],
    "Tiger Trout": [(74, 36, 22), (150, 74, 34), (222, 132, 58), (250, 220, 130)],
    "Sturgeon": [(38, 38, 50), (68, 70, 86), (108, 112, 128), (178, 182, 196)],
    "Golden Fish": [(170, 88, 10), (240, 168, 20), (255, 214, 64), (255, 250, 190)],
    "Sardine": [(56, 82, 120), (108, 146, 184), (172, 204, 226), (240, 250, 255)],
    "Anchovy": [(26, 62, 122), (44, 112, 190), (92, 168, 230), (200, 236, 255)],
    "Herring": [(20, 74, 90), (36, 128, 140), (98, 186, 186), (212, 244, 236)],
    "Bream": [(130, 52, 82), (200, 94, 120), (240, 148, 160), (255, 220, 216)],
    "Red Mullet": [(112, 18, 28), (190, 38, 44), (236, 82, 72), (255, 180, 150)],
    "Flounder": [(108, 86, 62), (160, 134, 98), (204, 182, 142), (244, 230, 200)],
    "Salmon": [(150, 60, 48), (222, 104, 80), (250, 156, 124), (255, 216, 190)],
    "Tuna": [(14, 26, 66), (28, 54, 116), (56, 98, 170), (168, 200, 236)],
    "Anglerfish": [(34, 16, 48), (72, 38, 92), (120, 72, 142), (255, 226, 110)],
    "Glacier Fish": [(40, 130, 176), (96, 202, 230), (174, 242, 250), (255, 255, 255)],
}


def foods(a):
    cooked = food(4, 2)
    brown = [(92, 52, 28), (156, 96, 48), (212, 150, 82), (250, 206, 140)]
    a.add("item_Honey", food(7, 8))
    a.add("item_Cheese", food(6, 0))
    a.add("item_Butter", icon(drawn(BUTTER, {"w": (255, 252, 224), "y": (255, 226, 120), "o": (222, 168, 60)}), ink=True))
    a.add("item_Jam", recolored(food(7, 8), -34, 1.1, 0.95))
    a.add("item_Fried Egg", food(7, 1))
    a.add("item_Cake", icon(drawn(CAKE, {**RED, "y": (240, 196, 130), "o": WOOD["o"]}), ink=True))
    a.add("item_Egg", food(6, 1))
    a.add("item_Milk", food(7, 0))
    a.add("item_Animal Feed", food(1, 8))
    a.add("item_Bread", icon(drawn(BREAD, WOOD), ink=True))
    a.add("item_Baked Potato", tinted(food(0, 10), brown))
    a.add("item_Corn on the Cob", recolored(food(0, 7), -12, 1.0, 0.92))
    a.add("item_Fried Mushrooms", dish((206, 158, 108), (134, 78, 48), (244, 216, 170)))
    a.add("item_Salad", dish((106, 190, 78), (228, 59, 68), (48, 124, 66)))
    a.add("item_Vegetable Mix", dish((248, 148, 40), (106, 190, 78), (250, 214, 84)))
    a.add("item_Rice Bowl", dish((255, 252, 240), (226, 226, 226), (255, 255, 255)))
    a.add("item_Pumpkin Soup", dish((250, 146, 40), (255, 188, 92), (222, 112, 24)))
    a.add("item_Baked Fish", tinted(cooked, brown))
    a.add("item_Maki Sushi", icon(drawn(SUSHI, {"k": (34, 60, 52), "w": (255, 252, 240), "r": (238, 110, 80), "R": (255, 170, 130), "g": (106, 190, 78), "G": (48, 124, 66)}), ink=True))
    a.add("item_Fish Stew", dish((196, 92, 48), (156, 200, 226), (236, 146, 76)))
    crust = {"y": (244, 200, 126), "o": (206, 146, 78), "b": (150, 92, 48)}
    a.add("item_Tarte aux fraises", icon(drawn(TART, {**crust, "r": (200, 40, 54), "R": (255, 120, 110)}), ink=True))
    a.add("item_Tarte aux myrtilles", icon(drawn(TART, {**crust, "r": (72, 62, 168), "R": (138, 134, 226)}), ink=True))
    leaf = {"g": (106, 190, 78), "G": (48, 124, 66)}
    china = {**leaf, "w": (255, 252, 240), "l": (192, 203, 220)}
    seared = {"r": (124, 62, 34), "R": (196, 118, 66)}
    a.add("item_Meat", food(2, 0))
    a.add("item_Prime Meat", food(0, 1))
    a.add("item_Meat Skewer", icon(drawn(SKEWER, {**WOOD, **seared, "w": (250, 226, 170)}), ink=True))
    a.add("item_Farm Omelette", icon(drawn(OMELETTE, {**leaf, "y": (250, 200, 80), "Y": (255, 232, 140), "o": (206, 140, 50), "r": (228, 59, 68)}), ink=True))
    a.add("item_Fish Pie", icon(drawn(TART, {**crust, "r": (92, 168, 200), "R": (244, 226, 180)}), ink=True))
    a.add("item_Hunter Stew", dish((134, 72, 42), (248, 148, 40), (106, 190, 78)))
    a.add("item_Honey Roast", food(1, 1))
    a.add("item_Harvest Cauldron", dish((250, 146, 40), (250, 224, 92), (48, 144, 66)))
    a.add("item_Creamy Salmon", icon(drawn(PLATE, {**china, "r": (226, 108, 84), "R": (255, 168, 138)}), ink=True))
    a.add("item_Herb Tuna", icon(drawn(PLATE, {**china, "r": (128, 30, 52), "R": (204, 66, 88)}), ink=True))
    a.add("item_Mushroom Risotto", dish((255, 240, 204), (150, 92, 58), (240, 214, 160)))
    a.add("item_Jungle Feast", icon(drawn(FEAST, {**leaf, **seared, "w": (255, 244, 224), "y": WOOD["y"], "o": WOOD["o"]}), ink=True))
    a.add("item_Glacier Sashimi", icon(drawn(PLATE, {**china, "r": (96, 190, 226), "R": (184, 238, 250), "l": (124, 160, 200)}), ink=True))
    a.add("item_Golden Banquet", icon(drawn(FEAST, {**leaf, "r": (214, 132, 30), "R": (255, 200, 70), "w": (255, 250, 200), "y": (255, 214, 64), "o": (190, 120, 20)}), ink=True))
    for name, tones in FISH.items():
        a.add(f"item_{name}", tinted(food(7, 2), tones))


def goods(a):
    animals = BASE / "Animals"
    a.add("item_Cloth", icon(drawn(CLOTH, {"r": (40, 92, 160), "R": (84, 150, 220), "w": (214, 236, 255)}), ink=True))
    a.add("item_Wool", icon(drawn(WOOL, CREAM), ink=True))
    a.add("item_Bait", icon(drawn(WORM, {"r": (176, 74, 92), "R": (246, 150, 150)}), ink=True))
    a.add("fish_bobber", icon(drawn([".rr.", "rRRr", "rRRr", "wwww", "wwww", ".ww."], RED), ink=True))
    a.add("item_Great Healing Potion", flask(4, 2))
    a.add("item_Stamina Tonic", flask(2, 1))
    a.add("icon_potion", flask(0, 1))
    a.add("item_Fishing Rod", tool(7))
    a.add("item_Scroll", icon(drawn(SCROLL, {"y": (250, 226, 170), "o": (214, 160, 96), "b": (142, 88, 62)}), ink=True))
    a.add("item_Arcane", ore(5, 4))
    beast = lambda path, x, y, s=32: icon(flat(cut(animals / path, x, y, s, s)))
    a.add("item_Chicken", beast("Chicken/Chicken_01.png", 0, 0))
    a.add("item_Sheep", beast("Sheep/Sheep_01.png", 0, 0))
    a.add("item_Cow", beast("Cow/Cow_01.png", 0, 0))
    pets = ["Duck/Duck_01.png", "Duck/Duck_in_a_hat.png", "Chicken/Rooster.png", "Pig/Pig_01.png", "Pig/Pig_05.png", "Mouse/Mouse_01.png"]
    for i, path in enumerate(pets):
        a.add(f"item_Pet {i}", beast(path, 0, 0))
    horse = sheet(animals / "Horse/Horse_01.png")
    a.add("icon_horse", icon(flat(horse.crop((0, 0, 48, 48) if horse.width % 48 == 0 else (0, 0, 32, 32)))))
    a.add("icon_boat", icon(dry(flat(cut(BASE / "Outdoor decoration/Boat.png", 0, 0, 48, 48)))))
    fires = BASE / "Outdoor decoration/Outdoor_Decor_Animations/Other_Animations/Campfire_Anim.png"
    a.add("item_Campfire", icon(flat(cut(fires, 0, 0, 16, 32))))
    a.add("item_Cooking Pot", icon(flat(cut(V2 / "Cute_Fantasy_MilitaryCamp/Campfire_Pot_Anim.png", 0, 0, 48, 48))))


CRYSTAL = {
    "FieldAmber": (4, 1, None),
    "ForestEmerald": (1, 3, None),
    "DesertGlass": (1, 2, None),
    "TaigaQuartz": (1, 0, [(150, 84, 120), (222, 146, 178), (250, 200, 218), (255, 244, 250)]),
    "AncientIce": (1, 0, [(74, 120, 176), (148, 200, 232), (208, 240, 252), (255, 255, 255)]),
    "MountainAmethyst": (1, 0, [(66, 32, 112), (118, 66, 178), (170, 118, 228), (228, 200, 255)]),
    "JungleRuby": (4, 2, None),
    "EternalSapphire": (4, 0, None),
}


def materials(a):
    a.add("icon_seed", ore(3, 5))
    a.add("icon_wood", icon(drawn(PLANK, WOOD), ink=True))
    a.add("icon_stone", ore(0, 5))
    a.add("icon_grass", icon(flat(cut(BASE / "Outdoor decoration/Outdoor_Decor.png", 96, 48, 16, 16)), ink=False))
    a.add("icon_log", ore(0, 4))
    a.add("icon_pickaxe", tool(2))
    a.add("icon_axe", tool(3))
    a.add("icon_shovel", tool(1))
    a.add("icon_hoe", tool(5))
    a.add("icon_watering_can", tool(6))
    a.add("icon_arrow_item", icon(drawn(ARROW, {**GREY, **WOOD, **RED, "w": GREY["w"]}), ink=True))
    a.add("icon_stick", ore(2, 4))
    a.add("icon_pebble", ore(0, 0))
    a.add("icon_rope", icon(drawn(ROPE, {"y": (240, 204, 140), "o": (190, 136, 80)}), ink=True))
    a.add("icon_leather", ore(4, 4))
    a.add("icon_feather", tinted(ore(3, 4), [(110, 124, 150), (160, 176, 200), (214, 226, 238), (255, 255, 255)]))
    a.add("icon_spore", recolored(food(5, 0), 60, 1.0, 1.0))
    a.add("icon_mushroom", food(4, 0))
    a.add("icon_coal", tinted(ore(0, 5), [(26, 24, 36), (44, 42, 58), (66, 66, 86), (110, 112, 136)]))
    a.add("icon_copper_ore", ore(0, 1))
    a.add("icon_iron_ore", tinted(ore(0, 0), [(74, 62, 66), (136, 110, 104), (190, 160, 148), (236, 218, 206)]))
    a.add("icon_gold_ore", ore(0, 2))
    a.add("icon_copper_ingot", ore(2, 1))
    a.add("icon_iron_ingot", ore(2, 0))
    a.add("icon_gold_ingot", ore(2, 2))
    a.add("icon_bandage", icon(drawn(BAND, CREAM), ink=True))
    a.add("icon_metal_part", icon(drawn(GEAR, GREY), ink=True))
    a.add("icon_bone", ore(1, 4))
    a.add("icon_slime_gel", recolored(ore(5, 4), 175, 0.9, 0.95))
    a.add("icon_amulet", icon(drawn(AMULET, {"y": (255, 214, 96), "o": (214, 146, 40), "r": (158, 40, 53), "R": (228, 59, 68), "w": (255, 220, 210)}), ink=True))
    for relic, (x, y, tones) in CRYSTAL.items():
        a.add(relic, ore(x, y) if tones is None else tinted(ore(x, y), tones))


def gear(a):
    sickle = icon(drawn(SICKLE, {**GREY, **WOOD}), ink=True)
    kinds = [tool(4), tool(3), tool(2), tool(5), tool(1), sickle, tool(0)]
    helmet = icon(flat(cut(OUT / "Hero/Plate_Helmet.png", 16, 16, 32, 40)))
    pieces = [helmet, *(icon(drawn(art, GREY), ink=True) for art in (CHEST, LEGS, BOOTS))]
    for m, tones in enumerate(METAL):
        for k, art in enumerate(kinds):
            a.add(f"wae_{m}_{k}", tinted(art, tones, bark if k == 6 else steel))
        for p, art in enumerate(pieces):
            a.add(f"wae_armor_{m}_{p}", tinted(art, tones))


def bake():
    a = Atlas("Items", 340)
    for part in (crops, foods, goods, materials, gear):
        part(a)
    a.bake()


if __name__ == "__main__":
    bake()
