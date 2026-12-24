import glob, json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../crates/idlecore-client/assets/audio")
LEVELS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "levels.json")
SR = 44100
PACKS = {
    "R": ("RPG Audio", "RPG Audio/Audio"), "F": ("Foley Sounds", "Foley Sounds/Audio/*"), "I": ("Impact Sounds", "Impact Sounds/Audio"),
    "U": ("UI Audio", "UI Audio/Audio"), "N": ("Interface Sounds", "Interface Sounds/Audio"), "C": ("Casino Audio", "Casino Audio/Audio"),
    "J": ("Music Jingles", "Music Jingles/*"), "A": ("Retro Sounds 1", "Retro Sounds 1/Audio"), "B": ("Retro Sounds 2", "Retro Sounds 2/Audio"),
    "S": ("Sci-Fi Sounds", "Sci-Fi Sounds/Audio"), "D": ("Digital Audio", "Digital Audio/Audio"), "L": ("Music Loops", "Music Loops/*"),
    "M": ("Voiceover Pack", "Voiceover Pack/Audio (Male)"), "W": ("Voiceover Pack", "Voiceover Pack/Audio (Female)"), "V": ("Voiceover Pack Fighter", "Voiceover Pack Fighter/Audio"),
}


def L(src, pitch=1.0, db=0.0, at=0.0, cut=None, low=None, high=None, grab=None, to=1.0, rough=0, drive=0, ease=0):
    return dict(src=src, pitch=pitch, db=db, at=at, cut=cut, low=low, high=high, grab=grab, to=to, rough=rough, drive=drive, ease=ease)


def timber(cracks, i):
    snaps = [L("I:impactWood_light_00%d" % ((i + n) % 5), 1.9 - 0.12 * n, n - 7, t, high=300) for n, t in enumerate(cracks)]
    split = [L("R:chop", 0.7, -2, cracks[-1]), L("I:impactPlank_medium_00%d" % i, 1.5, -6, cracks[-1], 0.25, high=250)]
    leaves = [L("I:footstep_grass_00%d" % ((i + n) % 5), 1.1 + 0.1 * (n % 3), 5 + n * 1.2, 0.36 + 0.075 * n, 0.25, high=450, ease=0.03) for n in range(6)]
    ground = [L("I:impactWood_medium_00%d" % i, 0.85, 0, 0.84, high=90), L("I:impactSoft_medium_00%d" % i, 1.0, -5, 0.84, high=90)]
    rustle = [L("I:footstep_grass_00%d" % ((i + n) % 5), 1.0, 3 - 3 * n, 0.86 + 0.1 * n, 0.35, high=350, ease=0.01) for n in range(3)]
    return snaps + split + leaves + ground + rustle


CRACKLY = {"slime", "snail", "bone", "orc", "shroom"}


def goblin(src, secs, pitch=1.5, to=1.0, at=0.0, db=0.0):
    return L(src, pitch, db, at, grab=secs, to=to, rough=41, drive=2.5, high=350)


def orc(src, secs, pitch=0.7, to=1.0, at=0.0, db=0.0):
    return L(src, pitch, db, at, grab=secs, to=to, rough=31, drive=6, low=4200, high=260)


def raider(src, secs, pitch=0.95, to=1.0, at=0.0, db=0.0):
    return L(src, pitch, db, at, grab=secs, to=to, drive=1.2)


def boar(src, secs, pitch=0.6, to=1.0, at=0.0, db=0.0):
    return L(src, pitch, db, at, grab=secs, to=to, rough=23, drive=5, low=1900)


def vulture(src, secs, pitch=1.75, to=0.85, at=0.0, db=0.0):
    return L(src, pitch, db, at, grab=secs, to=to, rough=72, drive=5, high=900)


def rattle(times, pitch=1.4, db=0.0, src="I:impactWood_light_00%d"):
    return [L(src % (i % 5), 2 * pitch * (1 + 0.07 * ((i * 3) % 4 - 1.5)), db - i * 0.8, t, high=600) for i, t in enumerate(times)]


def each(pattern, keys, **kw):
    return [[L(pattern.format(k), **kw)] for k in keys]


def plus(base, extra):
    return [b + e for b, e in zip(base, extra)]


def beats(src, times, **kw):
    return [L(src, at=t, **kw) for t in times]


O = ["000", "001", "002", "003", "004"]
CUES = {
    "step_grass": each("I:footstep_grass_{}", O),
    "step_dirt": each("R:footstep0{}", range(6)),
    "step_sand": each("I:footstep_carpet_{}", O),
    "step_snow": each("I:footstep_snow_{}", O),
    "step_stone": each("I:footstep_concrete_{}", O),
    "swing_blade": plus(each("F:woosh{}", [2, 3, 4, 7, 5], pitch=1.25), each("R:knifeSlice{}", ["", "2", "", "2", ""], pitch=1.3, db=-14, cut=0.2)),
    "swing_heavy": each("F:woosh{}", [2, 3, 7, 4, 5], pitch=0.8),
    "swing_light": each("F:woosh{}", [1, 5, 6, 8, 4], pitch=1.15),
    "bow_shot": [[L("N:pluck_00%d" % a, p, 0), L("F:woosh%d" % w, 1.6, -3, 0.02), L("I:impactPlank_medium_00%d" % a, 1.4, -8)] for a, w, p in [(1, 1, 0.45), (2, 5, 0.42), (1, 8, 0.4)]],
    "dash": plus(each("F:woosh{}", [2, 3, 7, 2], pitch=0.95), each("R:cloth{}", [2, 4, 3, 1], pitch=1.4, db=-10, cut=0.25)),
    "dodge": plus(each("R:cloth{}", [2, 4, 3], pitch=1.5, cut=0.25), each("F:woosh{}", [1, 5, 8], db=-2)),
    "hit": each("I:impactPunch_medium_{}", O),
    "crit": plus(each("I:impactPunch_heavy_{}", O), each("I:impactPlate_heavy_{}", O, db=-9, pitch=1.2)),
    "hurt": plus(each("I:impactSoft_heavy_{}", O), each("I:impactPunch_medium_{}", O, db=-6, pitch=0.85)),
    "grunt": [[L("I:impactSoft_medium_00%d" % i, 0.8), L("R:cloth%d" % c, 1.3, -2, 0.01, 0.2), L("F:woosh%d" % w, 0.7, -9, 0.03, 0.2, 1500)] for i, (c, w) in enumerate([(1, 1), (2, 5), (3, 6), (4, 8), (1, 5)])],
    "death": [[L("I:impactPunch_heavy_00%d" % i, 0.8), L("R:dropLeather", 0.8, -2, 0.22), L("I:impactSoft_heavy_00%d" % i, 0.7, 0, 0.36), L("R:cloth%d" % (i + 1), 0.8, -5, 0.4, 0.4)] for i in range(3)],
    "respawn": each("J:jingles-pizzicato_{}", ["00"]),
    "hit_wet": [[L("I:impactPunch_medium_00%d" % i, 0.9, -4), L("F:sinkWater%d" % w, 1.5, 0, 0, 0.2), L("S:slime_000", 1.1 + i * 0.08, -5, 0.01, 0.16)] for i, w in enumerate([1, 2, 3, 4])],
    "hit_bone": [[L("I:impactPunch_medium_00%d" % i, 1.1, -5), L("I:impactWood_light_00%d" % i, 1.25), L("I:impactPlank_medium_00%d" % i, 1.7, -6, 0.015)] for i in range(4)],
    "hit_shell": [[L("I:impactPunch_medium_00%d" % i, 1.0, -5), L("F:stoneHit%d" % (i + 1), 1.3), L("I:impactPlate_light_00%d" % i, 1.1, -10)] for i in range(4)],
    "slime_pain": [[L("S:slime_000", p, 0, 0, 0.22), L("F:sinkWater%d" % w, 1.6, -4, 0.02, 0.18)] for p, w in [(1.5, 1), (1.3, 2), (1.7, 3), (1.15, 4)]],
    "slime_wind": [[L("F:sinkWater%d" % w, 0.8, 0, 0, 0.3, to=1.6), L("F:drip%d" % d, 0.8, -7, 0.18)] for w, d in [(2, 1), (3, 3), (4, 4)]],
    "slime_death": [[L("I:impactSoft_heavy_00%d" % i, 1.2, -9, 0, 0.2), L("S:slime_000", 0.85 + i * 0.1, 0, 0.02, 0.45), L("F:sinkWater%d" % w, 0.9, -2, 0.04, 0.4), L("F:drip%d" % (i + 1), 1.1, -10, 0.34)] for i, w in enumerate([4, 2, 3])],
    "goblin_pain": [[goblin(v, 0.17, p, 0.8)] for v, p in [("M:hold", 1.55), ("M:go", 1.65), ("M:war_get_down", 1.5), ("M:wrong", 1.7)]],
    "goblin_wind": [
        [goblin("M:war_go_go_go", 0.1, 1.45), goblin("M:war_go_go_go", 0.1, 1.55, at=0.12), goblin("M:war_go_go_go", 0.13, 1.7, at=0.24)],
        [goblin("M:war_look_out", 0.28, 1.35, 1.3)],
        [goblin("M:level", 0.12, 1.6), goblin("M:hold", 0.18, 1.45, 1.25, 0.14)],
        [goblin("M:war_reloading", 0.3, 1.5, 1.25)]],
    "goblin_death": [[goblin(v, 0.5, p, 0.5), L("I:impactSoft_heavy_00%d" % i, 1.2, -8, 0.3, 0.2)] for i, (v, p) in enumerate([("M:you_lose", 1.7), ("M:war_fire_in_the_hole", 1.6), ("M:wrong", 1.75)])],
    "bone_pain": [rattle([0, 0.035, 0.08], 1.35), rattle([0, 0.05, 0.085], 1.2), rattle([0.0, 0.03, 0.1], 1.5)],
    "bone_wind": [rattle([0, 0.06, 0.11, 0.155, 0.2, 0.24], p) + [L("R:creak%d" % c, 1.5, -9, 0, 0.3)] for p, c in [(1.5, 1), (1.3, 2), (1.65, 3)]],
    "bone_death": [rattle([0, 0.05, 0.12, 0.17, 0.26, 0.33, 0.42, 0.5], p) + [L("I:impactPlank_medium_00%d" % i, 1.1, -2, 0.02), L("I:impactWood_medium_00%d" % i, 0.9, -5, 0.3)] for i, p in enumerate([1.1, 1.25, 0.95])],
    "vulture_pain": [[vulture(v, 0.18, p, 0.8)] for v, p in [("W:go", 1.8), ("W:war_hold", 1.9), ("W:level", 1.65)]],
    "vulture_wind": [[vulture(v, 0.32, p, 0.75), L("R:cloth%d" % c, 0.9, -4, 0.05, 0.3)] for v, p, c in [("W:war_go_go_go", 1.6, 1), ("W:you_win", 1.75, 2), ("W:war_fire_in_the_hole", 1.55, 4)]],
    "vulture_death": [[vulture(v, 0.5, p, 0.45), L("R:cloth%d" % c, 0.8, -4, 0.3, 0.3)] for v, p, c in [("W:you_lose", 1.8, 1), ("W:time_over", 1.7, 3), ("W:wrong", 1.9, 2)]],
    "raider_pain": [[raider(v, 0.2, p, 0.85)] for v, p in [("M:hold", 0.95), ("M:wrong", 1.0), ("M:go", 0.9), ("M:war_look_out", 0.92)]],
    "raider_wind": [[raider(v, 0.28, p, 1.15), L("F:woosh%d" % w, 1.0, -8, 0.1)] for v, p, w in [("M:war_get_down", 0.9, 2), ("M:war_go_go_go", 0.95, 4), ("M:war_target_destroyed", 0.88, 7)]],
    "raider_death": [[raider(v, 0.55, p, 0.65), L("I:impactSoft_heavy_00%d" % i, 1.0, -6, 0.38, 0.25), L("R:dropLeather", 0.9, -6, 0.4)] for i, (v, p) in enumerate([("M:you_lose", 0.95), ("M:war_fire_in_the_hole", 0.9), ("M:game_over", 0.92)])],
    "boar_pain": [[boar(v, 0.2, p, 1.25)] for v, p in [("M:wrong", 0.85), ("M:hold", 0.9), ("M:go", 0.8)]],
    "boar_wind": [[boar(v, 0.13, p), boar(v, 0.22, p * 0.95, 0.8, 0.17), L("I:footstep_grass_00%d" % i, 0.7, -5, 0.1)] for i, (v, p) in enumerate([("M:wrong", 0.62), ("M:9", 0.6), ("M:you_win", 0.65)])],
    "boar_death": [[L(v, p, grab=0.45, to=0.55, rough=33, drive=4, high=300), L("I:impactSoft_heavy_00%d" % i, 0.9, -4, 0.32, 0.25)] for i, (v, p) in enumerate([("W:war_go_go_go", 1.25), ("W:you_lose", 1.35), ("W:wrong", 1.3)])],
    "orc_pain": [[orc(v, 0.26, p * 1.25, 0.85)] for v, p in [("V:loser", 0.75), ("V:fight", 0.7), ("V:winner", 0.72)]],
    "orc_wind": [[orc(v, 0.42, p * 1.25, 1.2), L("F:woosh%d" % w, 0.7, -8, 0.15)] for v, p, w in [("V:ready", 0.65, 3), ("V:combo", 0.62, 7), ("V:kill_him", 0.66, 2)]],
    "orc_death": [[orc(v, 0.65, p * 1.3, 0.6), L("I:impactPunch_heavy_00%d" % i, 0.8, -4, 0.42, 0.3)] for i, (v, p) in enumerate([("V:you_lose", 0.75), ("V:loser", 0.7), ("V:winner", 0.72)])],
    "shroom_pain": [[L("I:impactSoft_medium_00%d" % i, 1.9, -3, high=180), L("R:cloth%d" % c, 1.6, 1, 0.01, 0.16), L("F:drip%d" % c, 0.9, -3, 0.03)] for i, c in enumerate([1, 2, 3])],
    "shroom_wind": [[L("S:thrusterFire_00%d" % i, 1.6, 0, 0, 0.35, 3000, 450, to=1.6), L("F:drip%d" % (i + 1), 0.7, -3, 0.16)] for i in range(3)],
    "shroom_death": [[L("I:impactSoft_heavy_00%d" % i, 1.4, -8, 0, 0.2), L("S:thrusterFire_00%d" % i, 2.0, 0, 0.03, 0.5, 4000, 400, to=0.6), L("I:footstep_snow_00%d" % i, 0.9, 0, 0.05)] for i in range(3)],
    "snail_pain": [[L("F:stoneHit%d" % (i + 1), 1.6, -4), L("S:slime_000", 1.6 + i * 0.15, 0, 0.02, 0.18)] for i in range(3)],
    "snail_wind": [[L("F:sinkDrain%d" % d, p, 0, 0, 0.32, to=1.7), L("S:slime_000", 1.3, -6, 0.08, 0.2)] for d, p in [(1, 1.2), (2, 1.2), (1, 1.45)]],
    "snail_death": [[L("F:stoneHit%d" % (i + 1), 0.9), L("I:impactPlate_light_00%d" % i, 0.8, -8, 0.02), L("S:slime_000", 0.9, -2, 0.08, 0.4), L("F:stonesHit%d" % (1 + i % 2), 1.4, -8, 0.16)] for i in range(3)],
    "enemy_shot": [[L("N:pluck_00%d" % a, p, 0), L("F:woosh%d" % w, 1.3, -4, 0.02, 0.25)] for a, w, p in [(1, 6, 0.34), (2, 5, 0.32), (1, 1, 0.3)]],
    "blast": [[L("S:explosionCrunch_00%d" % a, 1.2, 0, 0, 0.8), L("S:lowFrequency_explosion_00%d" % b, 1.5, -4, 0, 0.6)] for a, b in [(0, 1), (3, 0), (2, 1)]],
    "boss_roar": [[L(v, 0.42, 0, 0.03, grab=1.0, to=0.8, rough=21, drive=5, low=2200), L("A:rumble%d" % i, 0.6, -7, low=900), L("S:lowFrequency_explosion_001", 1, -6)] for i, v in [(1, "V:loser"), (2, "V:winner"), (3, "V:you_lose")]],
    "chop": [[L("R:chop", p), L("I:impactWood_medium_00%d" % i, 1.3, -3, high=170), L("I:impactWood_light_00%d" % i, 1.7, -7, 0.012, high=300), L("I:footstep_grass_00%d" % i, 1.5, -13, 0.07, 0.2, high=600, ease=0.02)] for i, p in enumerate([1.0, 0.92, 1.08, 0.86, 1.13])],
    "tree_fall": [timber([0, 0.13, 0.22, 0.28, 0.33], 0), timber([0, 0.1, 0.21, 0.27, 0.34], 1), timber([0, 0.15, 0.23, 0.3, 0.35], 2)],
    "mine": each("I:impactMining_{}", O),
    "rock_break": [[L("F:stoneDragHit%d" % i, 1.1, -6, 0.08), L("I:impactMining_00%d" % i, 0.8), L("F:rockHit%d" % r, 0.8, -3, 0.03)] for i, r in [(1, 1), (2, 2), (3, 1)]],
    "dig": [[L("I:footstep_snow_00%d" % i, 0.7), L("F:stoneDragHit3", 1.3, -9, 0.04, 0.3, 2500), L("I:impactSoft_medium_00%d" % i, 1, -4)] for i in range(3)],
    "plant": plus(each("I:impactSoft_medium_{}", O), each("I:footstep_grass_{}", O, db=-2, at=0.05)),
    "harvest": [[L("I:footstep_grass_%s" % o, 1.1), L("R:knifeSlice%s" % k, 1.2, -12, 0, 0.2), L("R:cloth4", 1.6, -8, 0.03, 0.2)] for o, k in zip(O, ["", "2", "", "2", ""])],
    "forage": [beats("I:footstep_grass_%s" % O[i], [0, 0.09, 0.2]) + [L("R:cloth%d" % c, 1.7, -8, 0.02, 0.3)] for i, c in enumerate([2, 4, 3])],
    "water": each("F:sinkWater{}", range(1, 5), cut=0.8),
    "splash": [[L("F:sinkWater%d" % w, 0.65, 0, 0.02, 0.9), L("I:impactSoft_heavy_00%d" % i, 1, -4), L("F:drip4", 0.8, -10, 0.3)] for i, w in [(0, 4), (1, 2)]],
    "stroke": [[L("F:sinkWater%d" % w, p, 0, 0, 0.5, 3000)] for w, p in [(2, 0.8), (3, 0.85), (2, 0.95)]],
    "fish_plop": [[L("F:drip%d" % d, 0.55), L("F:sinkWater%d" % w, 1.3, -10, 0.06, 0.25)] for d, w in [(2, 2), (3, 3)]],
    "fish_reel": [beats("U:switch12", [i * 0.065 for i in range(12)], pitch=0.9)],
    "fish_catch": [[L("F:sinkWater%d" % w, 1.15, 0, 0, 0.6), L("F:drip%d" % d, 0.9, -4, 0.25)] for w, d in [(2, 1), (3, 4), (4, 1)]],
    "fish_jingle": each("J:jingles-pizzicato_{}", ["03"]),
    "fish_miss": [[L("F:drip%d" % d, 0.6), L("N:minimize_00%d" % m, 1, -8, 0.1)] for d, m in [(1, 8), (3, 6)]],
    "craft_wood": [[L("I:impactWood_medium_00%d" % i), L("I:impactWood_medium_00%d" % (i + 1), 1.08, -1, 0.17), L("I:impactPlank_medium_00%d" % i, 1, -4, 0.34)] for i in range(4)],
    "craft_metal": [[L("I:impactMetal_medium_00%d" % i), L("F:hitHelmet%d" % (i + 1), 0.8, -10), L("I:impactMetal_light_00%d" % i, 1, -5, 0.16)] for i in range(5)],
    "craft_fire": [[L("S:thrusterFire_00%d" % i, 1.0, 0, 0, 0.8, 2600), L("I:impactGeneric_light_00%d" % i, 1.2, -4, 0.12)] for i in range(3)],
    "craft_cook": each("R:metalPot{}", [1, 2, 3]),
    "craft_hand": [[L("R:handleSmallLeather")], [L("R:handleSmallLeather2")], [L("R:cloth2", 1.2)], [L("R:beltHandle1", 0.8), L("R:cloth4", 1.2, -4)]],
    "pickup": [[L("N:drop_00%d" % d, p), L("N:pluck_001", p * 0.8, -12, 0.03)] for d, p in [(1, 1.0), (2, 1.1), (3, 1.15), (4, 1.2), (1, 1.12)]],
    "coins": [[L("R:handleCoins")], [L("R:handleCoins2")], [L("C:chips-handle-4")], [L("C:chips-handle-6")], [L("R:handleCoins2", 1.12)]],
    "loot_gear": [[L("F:swordSlide1")], [L("F:swordSlide3")], [L("F:platesHit5"), L("R:beltHandle2", 1, -4, 0.05)], [L("F:platesHit6"), L("R:drawKnife1", 1, -4, 0.05)]],
    "eat": [[L("N:scratch_00%d" % a, 0.55, 0, 0, 0.16, 3500), L("N:scratch_00%d" % b, 0.6, -2, 0.2, 0.16, 3500), L("N:scratch_00%d" % a, 0.5, -4, 0.4, 0.14, 3000)] for a, b in [(1, 2), (2, 1), (4, 1), (5, 2)]],
    "drink": [beats("F:drip%d" % d, [0, 0.2, 0.4], pitch=p, low=2500) for d, p in [(2, 0.7), (3, 0.7), (2, 0.8), (3, 0.62)]],
    "bandage": each("R:cloth{}", range(1, 5)),
    "equip_weapon": [[L("R:drawKnife1")], [L("R:drawKnife2")], [L("R:drawKnife3")], [L("F:swordSlide1")], [L("F:swordSlide3")]],
    "equip": [[L("R:clothBelt")], [L("R:clothBelt2")], [L("R:beltHandle2")], [L("F:platesHit2"), L("R:cloth2", 1, -3)]],
    "unequip": [[L("R:dropLeather")], [L("R:handleSmallLeather")], [L("R:cloth2")]],
    "salvage": [[L("I:impactTin_medium_00%d" % i), L("I:impactPlank_medium_00%d" % i, 1, -2, 0.08), L("F:stonesHit1", 1.2, -10, 0.14)] for i in range(4)],
    "place": [[L("R:bookPlace%d" % b, 0.9), L("I:impactWood_medium_00%d" % i, 0.85, -2)] for i, b in enumerate([1, 2, 3, 1, 2])],
    "scroll_read": each("R:bookFlip{}", [1, 2, 3]),
    "scroll_write": [[L("N:scratch_00%d" % s, 1.0, 0, t, 0.12, 6000) for s, t in zip(o, [0, 0.14, 0.3])] for o in [(1, 2, 1), (2, 1, 2), (1, 1, 2)]],
    "skill": [[L("S:forceField_00%d" % i, 1.2), L("D:phaserUp%d" % p, 0.8, -8), L("F:woosh7", 0.9, -4)] for i, p in [(0, 1), (1, 3), (2, 5)]],
    "rest": each("J:jingles-pizzicato_{}", ["10"], pitch=0.85),
    "chest_open": [[L("R:doorOpen_1"), L("R:metalLatch", 1, -4)], [L("R:doorOpen_2"), L("R:metalLatch", 0.9, -4)], [L("R:creak3", 0.8, 0, 0.08), L("R:metalClick", 1, -4)]],
    "ui_click": each("U:click{}", range(1, 5)),
    "ui_hover": [[L("U:rollover2")], [L("U:rollover5")], [L("N:select_002")]],
    "ui_confirm": each("N:confirmation_00{}", range(1, 5)),
    "ui_error": each("N:error_00{}", [4, 6, 7, 8]),
    "ui_open": [[L("R:bookOpen")], [L("R:bookFlip3")], [L("R:bookOpen", 1.12)]],
    "ui_close": [[L("R:bookClose")], [L("R:bookClose", 1.12)], [L("R:bookPlace1")]],
    "ui_tab": [[L("N:switch_002")], [L("N:switch_007")], [L("N:toggle_001")]],
    "ui_drag": each("N:select_00{}", [3, 4, 5, 6]),
    "ui_drop": each("N:drop_00{}", range(1, 5)),
    "levelup": each("J:jingles-hit_{}", ["14", "10", "02"]),
    "upgrade_ok": [[L("I:impactMetal_medium_000"), L("J:jingles-hit_08", 1, -2, 0.1)], [L("I:impactMetal_medium_001"), L("J:jingles-hit_09", 1, -2, 0.1)]],
    "upgrade_fail": [[L("I:impactGlass_heavy_00%d" % i), L("I:impactMetal_heavy_00%d" % i, 0.8, -2), L("A:lose%d" % s, 0.8, -8, 0.12, low=3000)] for i, s in [(0, 3), (1, 2)]],
    "exhausted": [[L("F:woosh7", 0.5, low=1500), L("F:woosh2", 0.55, -4, 0.45, low=1500)], [L("F:woosh3", 0.5, low=1500), L("F:woosh7", 0.55, -4, 0.42, low=1500)]],
    "party_invite": each("N:question_00{}", [1, 4]),
}
LOUD_KNEE = -14.0
TOP = 0.56
LEVEL_OF = {"splash": "water", "stroke": "water"}
MUSIC = {
    "campos": ["Mishief Stroll", "Farm Frolics", "Farm Frolics", "Swinging Pants"],
    "floresta": ["Flowing Rocks", "Night at the Beach", "Night at the Beach", "Flowing Rocks"],
    "neve": ["Sad Town", "Sad Town", "Sad Descent", "Space Cadet"],
    "ermos": ["Retro Mystic", "Infinite Descent", "Infinite Descent", "Retro Mystic"],
}


def find(src):
    pack, name = src.split(":")
    hits = glob.glob(os.path.join(ROOT, PACKS[pack][1], name + ".ogg"))
    if len(hits) != 1:
        sys.exit(f"{src}: {hits}")
    return hits[0]


def decode(path, ch=1):
    out = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", str(ch), "-ar", str(SR), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(out, np.float32).reshape(-1, ch).astype(np.float64)


def encode(x, path, q):
    ch = x.shape[1]
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", str(ch), "-ar", str(SR), "-i", "-", "-bitexact", "-c:a", "pcm_s16le", "-f", "wav", path + ".wav"], input=x.astype(np.float32).tobytes(), check=True)
    subprocess.run(["oggenc", "-Q", "-q", str(q), "--serial", "1", "-o", path, path + ".wav"], check=True)
    os.remove(path + ".wav")


def loud(x):
    w = min(len(x), int(0.05 * SR))
    c = np.concatenate([[0], np.cumsum(x * x)])
    return 10 * np.log10(max((c[w:] - c[:-w]).max() / w, 1e-9))


def grabbed(x, secs):
    n = min(len(x), int(secs * SR))
    c = np.concatenate([[0], np.cumsum(x * x)])
    at = int(np.argmax(c[n:] - c[:-n])) if len(x) > n else 0
    x = x[at:at + n][::-1].copy()
    x /= max(np.abs(x).max(), 1e-6)
    t = np.linspace(0, 1, n)
    return x * np.minimum(1, t * secs / 0.008) * np.clip((1 - t) / 0.35, 0, 1) ** 1.2


def bent(x, pitch, to, cut):
    span = min(len(x) / pitch * 2 / (1 + to), cut * SR) if cut else len(x) / pitch * 2 / (1 + to)
    rate = pitch * np.concatenate([np.linspace(1, to, max(int(span), 2)), np.full(len(x) if cut else 0, to)])
    at = np.cumsum(rate)
    return np.interp(at[at < len(x) - 1], np.arange(len(x)), x)


def growl(x, hz, drive):
    t = np.arange(len(x)) / SR
    if hz:
        wobble = hz * t + 0.35 * np.sin(2 * np.pi * 7.3 * t) + 0.2 * np.sin(2 * np.pi * 13.1 * t)
        x = x * (0.3 + 0.7 * np.abs(np.sin(np.pi * wobble)) ** 0.7)
    return np.tanh(x * drive) / np.tanh(drive) if drive else x


def layer(l):
    x = decode(find(l["src"]))[:, 0]
    x = x / max(np.abs(x).max(), 1e-6)
    x = x[max(0, int(np.argmax(np.abs(x) > 0.02)) - 60):]
    if l["grab"]:
        x = grabbed(x, l["grab"] * l["pitch"] * (1 + l["to"]) / 2)
    if l["pitch"] != 1.0 or l["to"] != 1.0:
        x = bent(x, l["pitch"], l["to"], l["cut"])
    if l["rough"] or l["drive"]:
        x = growl(x, l["rough"], l["drive"])
    if l["low"]:
        f = np.fft.rfftfreq(len(x), 1 / SR)
        x = np.fft.irfft(np.fft.rfft(x) / (1 + (f / l["low"]) ** 4), len(x))
    if l["high"]:
        f = np.fft.rfftfreq(len(x), 1 / SR)
        x = np.fft.irfft(np.fft.rfft(x) * (1 - 1 / (1 + (f / l["high"]) ** 4)), len(x))
    if l["ease"]:
        x = x * np.minimum(1, np.arange(len(x)) / (l["ease"] * SR))
    if l["cut"]:
        x = fade(x[: int(l["cut"] * SR)], 0.08)
    return np.concatenate([np.zeros(int(l["at"] * SR)), x * 10 ** (l["db"] / 20)])


def fade(x, secs):
    n = min(len(x), int(secs * SR))
    x = x.copy()
    x[-n:] *= np.linspace(1, 0, n).reshape([-1] + [1] * (x.ndim - 1)) ** 1.5
    return x


def render(layers):
    parts = [layer(l) for l in layers]
    out = np.zeros(max(map(len, parts)))
    for p in parts:
        out[: len(p)] += p
    tail = np.nonzero(np.abs(out) > 0.004 * np.abs(out).max())[0][-1] + 1
    return fade(out[:tail], 0.03)


def limit(x, top):
    peak = np.abs(x) if x.ndim == 1 else np.abs(x).max(1)
    need = np.minimum(1.0, top / np.maximum(peak, 1e-9))
    look, slow = int(0.004 * SR), int(0.05 * SR)
    pad = np.pad(need, (slow, slow), constant_values=1.0)
    held = np.lib.stride_tricks.sliding_window_view(pad, 2 * look + 1).min(1)
    win = np.hanning(2 * look + 1)
    soft = np.convolve(held, win / win.sum(), "same")[slow - look : slow - look + len(need)]
    return x * (soft if x.ndim == 1 else soft[:, None])


def finish(x, target, squash=0):
    target = min(target, LOUD_KNEE + 0.3 * (target - LOUD_KNEE)) if target > LOUD_KNEE else target
    want = 10 ** ((target - loud(x)) / 20)
    room = TOP / np.abs(x).max()
    return limit(x * min(want, room * 10 ** (squash / 20)), TOP) if squash and want > room else x * min(want, room)


def sfx():
    levels = json.load(open(LEVELS))
    out = os.path.join(ROOT, "sfx")
    for f in glob.glob(out + "/*.ogg"):
        os.remove(f)
    jobs = [(c, i, v) for c, vs in CUES.items() for i, v in enumerate(vs, 1)]

    def run(j):
        c, i, v = j
        encode(finish(render(v), levels[LEVEL_OF.get(c, c)], 9 if c.split("_")[0] in CRACKLY else 0)[:, None], f"{out}/{c}_{i}.ogg", 3)

    with ThreadPoolExecutor(6) as p:
        list(p.map(run, jobs))


def music():
    for name, parts in MUSIC.items():
        seq = []
        for i, p in enumerate(parts):
            x = decode(find("L:" + p), 2)
            x = x * 10 ** ((-20 - 10 * np.log10(np.mean(x * x))) / 20)
            for _ in range(2 if len(x) < 20 * SR else 1):
                seq.append(x)
            if i + 1 == len(parts) or parts[i + 1] != p:
                seq[-1] = np.concatenate([fade(seq[-1], 2.5), np.zeros((int(1.2 * SR), 2))])
        encode(limit(np.concatenate(seq), 0.8), os.path.join(ROOT, "music", name + ".ogg"), 2)


def credits():
    used = {}
    for c, vs in CUES.items():
        for v in vs:
            for l in v:
                used.setdefault(l["src"].split(":")[0], set()).add(c)
    rows = [f"| {PACKS[p][0]} | {', '.join(sorted(used[p]))} |" for p in sorted(used, key=lambda p: PACKS[p][0])]
    tracks = [f"| music/{n}.ogg | {', '.join(dict.fromkeys(ps))} |" for n, ps in MUSIC.items()]
    open(os.path.join(ROOT, "CREDITS.md"), "w").write("\n".join([
        "# Audio credits", "",
        "Every sound and song in the game is made from packs by **Kenney** ([kenney.nl](https://kenney.nl)), released as",
        "[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) (public domain). `tools/audio/kenney.py` cuts, layers,",
        "retunes and levels the original files into `sfx/` and `music/`; its recipes say exactly which file each sound uses.", "",
        "## Sound effects", "", "| Pack | Sounds |", "|---|---|", *rows, "",
        "## Music (Music Loops pack)", "", "| File | Loops |", "|---|---|", *tracks, "",
        "## Ambience", "", "`ambience/rain.ogg` and `ambience/waterfall.ogg` are generated from noise by `tools/audio/ambience.py`.", ""]))


if __name__ == "__main__":
    if sys.argv[1:] == ["levels"]:
        stems = {}
        for f in glob.glob(os.path.join(ROOT, "sfx/*.ogg")):
            stems.setdefault(os.path.basename(f).rsplit("_", 1)[0], []).append(loud(decode(f)[:, 0]))
        json.dump({k: round(float(np.median(v)), 1) for k, v in sorted(stems.items())}, open(LEVELS, "w"), indent=1)
    else:
        sfx()
        music()
        credits()
