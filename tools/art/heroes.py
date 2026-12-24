from pack import BASE, blank, cut, flat, recolor, save, sheet

CELL = 64
COLS = 9
PLAYER = BASE / "Player"
SWORD = PLAYER / "Tools/Iron/Iron_Sword.png"
TOOLS = PLAYER / "Tools/Iron/Iron_Tools.png"
BOW = PLAYER / "Tools/Bow/Wooden_Bow.png"
ROD = PLAYER / "Tools/Fishing_Rod/Wooden_Fishing_Rod.png"
HORSE = PLAYER / "Player_Mounts/Horse/Player_Horse_Brown.png"
WATERLINE = 34


def rows(first):
    return (first, first + 2, first + 1)


CLIPS = [
    ("Idle", rows(0), range(6), None, None),
    ("Walk", rows(3), range(6), None, None),
    ("Sword", (6, 12, 9), range(4), SWORD, (0, 6, 3)),
    ("Sickle", (7, 13, 10), range(4), SWORD, (1, 7, 4)),
    ("Fists", (8, 14, 11), range(4), None, None),
    ("Bow", rows(23), range(5), BOW, rows(0)),
    ("Axe", rows(32), range(6), TOOLS, rows(0)),
    ("Pickaxe", rows(35), range(6), TOOLS, rows(3)),
    ("Hoe", rows(38), range(6), TOOLS, rows(6)),
    ("Watering", rows(41), range(6), TOOLS, rows(9)),
    ("PickUp", rows(29), range(6), None, None),
    ("Cheer", rows(26), range(6), None, None),
    ("Hurt", rows(20), [0, 0, 0], None, None),
    ("Dead", (15, 15, 15), range(4), None, None),
    ("Cast", rows(44), range(9), ROD, rows(0)),
    ("FishWait", rows(44), [7, 8, 7, 8], ROD, rows(0)),
    ("Reel", rows(47), range(8), ROD, rows(3)),
    ("Swim", rows(3), [0, 1, 3, 4], None, None),
    ("HorseIdle", rows(50), range(2), HORSE, rows(0)),
    ("HorseRun", rows(53), range(6), HORSE, rows(3)),
]

SKINS = {
    "Manu": {(246, 202, 159): (196, 128, 84), (210, 159, 112): (160, 94, 62), (233, 188, 149): (184, 116, 76)},
}
HEROES = {
    "Alex": ("Hair_2/Hair_2_Blonde.png", "Chest/Farmer_Shirt/Farmer_Shirt_1_Blue.png", "Legs/Farmer_Pants/Farmer_Pants_1_Blue.png", "Shoes_1_Brown.png"),
    "Josh": ("Hair_1/Hair_1_Black.png", "Chest/Lumberjack_Shirt/Lumberjack_Shirt_1_Green.png", "Legs/OG_Pants/Pants_1_Brown.png", "Shoes_1_Black.png"),
    "Lyria": ("Hair_4/Hair_4_Brown.png", "Chest/Royal_Shirt/Royal_Shirt_1_Red.png", "Legs/Royal_Pants/Royal_Pants_1_White.png", "Shoes_1_Red.png"),
    "Manu": ("Hair_3/Hair_3_Black.png", "Chest/OG_Shirt/Shirt_1_Pink.png", "Legs/OG_Pants/Pants_1_Purple.png", "Shoes_1_White.png"),
    "Tori": ("Hair_6/Hair_6_Ginger.png", "Chest/OG_Shirt/Shirt_1_Purple.png", "Legs/OG_Pants/Pants_1_Purple.png", "Shoes_1_Purple.png"),
}


def retimed(path, tool=False):
    out = blank(COLS * CELL, len(CLIPS) * 3 * CELL)
    for i, (name, body, frames, tool_path, tool_rows) in enumerate(CLIPS):
        source, picked = (tool_path, tool_rows) if tool else (path, body)
        if source is None:
            continue
        for d, row in enumerate(picked):
            for col, f in enumerate(frames):
                part = cut(source, f * CELL, row * CELL, CELL, CELL)
                if name == "Swim":
                    part.paste((0, 0, 0, 0), (0, WATERLINE, CELL, CELL))
                out.alpha_composite(part, (col * CELL, (i * 3 + d) * CELL))
    return flat(out)


def ripples(im):
    px = im.load()
    top = [c[0] for c in CLIPS].index("Swim") * 3 * CELL
    for d in range(3):
        for col in range(4):
            wide = 8 + col % 2
            for x in range(-wide, wide + 1):
                y = top + d * CELL + WATERLINE + (1 if abs(x) < wide - 2 else 0)
                px[col * CELL + 31 + x, y] = (214, 242, 255, 255) if (x + col) % 5 else (120, 196, 236, 255)
    return im


def bake():
    base = PLAYER / "Player_Base/Player_Base_animations.png"
    hands = retimed(PLAYER / "Hands/Hands_1_Bare.png")
    for name, (hair, chest, legs, shoes) in HEROES.items():
        tint = SKINS.get(name, {})
        body = recolor(retimed(base), tint)
        for part in (PLAYER / "Feet" / shoes, PLAYER / legs, PLAYER / chest):
            body.alpha_composite(retimed(part))
        save(body, f"Hero/{name}_Body.png")
        save(retimed(PLAYER / "Head" / hair), f"Hero/{name}_Hair.png")
        save(recolor(hands, tint), f"Hero/{name}_Hands.png")
    save(retimed(PLAYER / "Legs/Plate_Legs/Plate_Legs_Iron.png"), "Hero/Plate_Legs.png")
    save(retimed(PLAYER / "Chest/Plate_Chest/Plate_Chest_Iron.png"), "Hero/Plate_Chest.png")
    save(retimed(PLAYER / "Head/Plate_Helmet_1/Plate_Helmet_1_Iron.png"), "Hero/Plate_Helmet.png")
    save(retimed(PLAYER / "Feet/Shoes_1_White.png"), "Hero/Plate_Boots.png")
    tools = ripples(retimed(None, tool=True))
    mount = blank(*tools.size)
    first = [c[0] for c in CLIPS].index("HorseIdle") * 3 * CELL
    for row in (1, 2, 4, 5):
        box = (0, first + row * CELL, tools.width, first + (row + 1) * CELL)
        mount.paste(tools.crop(box), box)
        tools.paste((0, 0, 0, 0), box)
    save(tools, "Hero/Tools.png")
    save(mount, "Hero/Horse.png")


if __name__ == "__main__":
    bake()
