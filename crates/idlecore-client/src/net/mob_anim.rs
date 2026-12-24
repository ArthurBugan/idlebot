use bevy::prelude::*;
use std::collections::HashMap;

pub const WU_PER_PX: f32 = crate::player::PLAYER_SIZE / 32.0;

#[derive(Clone)]
pub struct Clip {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub cols: usize,
    pub rows: usize,
}

impl Clip {
    pub fn index(&self, col: usize, row: usize) -> usize {
        let row = if self.rows > 1 { row.min(self.rows - 1) } else { 0 };
        row * self.cols + col.min(self.cols - 1)
    }
}

#[derive(Clone)]
pub struct MobAnims {
    pub idle: Clip,
    pub walk: Clip,
    pub attack: Clip,
    pub hurt: Clip,
    pub dead: Clip,
    pub frame_px: u32,
    pub frame_w: u32,
    pub body_top: f32,
    pub strike_col: usize,
    pub foot_px: u32,
}

impl MobAnims {
    pub fn size_wu(&self) -> f32 {
        self.frame_px as f32 * WU_PER_PX
    }

    pub fn size_vec(&self) -> Vec2 {
        Vec2::new(self.frame_w as f32, self.frame_px as f32) * WU_PER_PX
    }

    pub fn foot_anchor(&self) -> bevy::sprite::Anchor {
        bevy::sprite::Anchor(Vec2::new(0.0, -0.5 + self.foot_px as f32 / self.frame_px as f32))
    }

    pub fn top_above_feet(&self) -> f32 {
        self.body_top - self.foot_px as f32 / self.frame_px as f32
    }
}

#[derive(Default, Clone)]
pub struct MobAnimLib {
    pub by_kind: HashMap<String, MobAnims>,
    pub bosses: HashMap<String, MobAnims>,
}

impl MobAnimLib {
    pub fn get(&self, kind: &str) -> Option<&MobAnims> {
        self.by_kind.get(kind).or_else(|| self.by_kind.get("Slime"))
    }

    pub fn look(&self, kind: &str, boss: bool) -> Option<&MobAnims> {
        if boss { self.bosses.get(kind).or_else(|| self.get(kind)) } else { self.get(kind) }
    }
}

type Sheet = (&'static str, u32, u32);

struct Spec {
    kinds: &'static [&'static str],
    dir: &'static str,
    px: u32,
    pw: u32,
    idle: Sheet,
    walk: Sheet,
    attack: Sheet,
    hurt: Sheet,
    dead: Sheet,
    body_top: f32,
    strike_col: usize,
    foot_px: u32,
}

const SLIME: (Sheet, Sheet, Sheet, Sheet) = (("Idle", 4, 4), ("Walk", 4, 4), ("Damage", 4, 4), ("Dead", 4, 4));

fn specs() -> Vec<Spec> {
    let slime = |kinds: &'static [&'static str], dir: &'static str| Spec {
        kinds,
        dir,
        px: 32,
        pw: 32,
        idle: SLIME.0,
        walk: SLIME.1,
        attack: SLIME.1,
        hurt: SLIME.2,
        dead: SLIME.3,
        body_top: 0.6,
        strike_col: 2,
        foot_px: 11,
    };
    let sprout = |kinds: &'static [&'static str], dir: &'static str| Spec {
        kinds,
        dir,
        px: 32,
        pw: 16,
        idle: ("Idle", 2, 4),
        walk: ("Walk", 4, 4),
        attack: ("Walk", 4, 4),
        hurt: ("Damage", 4, 4),
        dead: ("Dead", 8, 4),
        body_top: 0.75,
        strike_col: 2,
        foot_px: 2,
    };
    let myconid = |kinds: &'static [&'static str], dir: &'static str| Spec {
        kinds,
        dir,
        px: 32,
        pw: 32,
        idle: ("Idle", 4, 4),
        walk: ("Walk", 6, 4),
        attack: ("Attack", 6, 4),
        hurt: ("Damage", 4, 4),
        dead: ("Dead", 5, 4),
        body_top: 0.8,
        strike_col: 2,
        foot_px: 6,
    };
    let beast = |kinds: &'static [&'static str], dir: &'static str, body_top: f32| Spec {
        kinds,
        dir,
        px: 32,
        pw: 32,
        idle: ("Idle", 4, 4),
        walk: ("Walk", 4, 4),
        attack: ("Attack", 4, 4),
        hurt: ("Damage", 4, 4),
        dead: ("Dead", 4, 4),
        body_top,
        strike_col: 2,
        foot_px: 4,
    };
    vec![
        slime(&["Slime"], "Slimes/Green/Slime"),
        slime(&["Blue Slime"], "Slimes/Blue/Slime"),
        slime(&["Pink Slime"], "Slimes/Pink/Slime"),
        slime(&["Pupple Slime"], "Slimes/Pupple/Slime"),
        slime(&["Black Slime"], "Slimes/Black/Slime"),
        Spec { body_top: 0.85, foot_px: 10, ..slime(&["Big Slime"], "Slimes/Golden/Big_Slime") },
        Spec { body_top: 0.85, foot_px: 10, ..slime(&["Giant Slime"], "Slimes/Green/Big_Slime") },
        Spec {
            kinds: &["Spear Goblin"],
            dir: "Goblins/Spear_Goblin",
            px: 32,
            pw: 32,
            idle: ("Idle", 4, 4),
            walk: ("Walk", 6, 4),
            attack: ("Spear", 6, 4),
            hurt: ("Damage", 4, 4),
            dead: ("Dead", 4, 4),
            body_top: 0.85,
            strike_col: 2,
            foot_px: 6,
        },
        Spec {
            kinds: &["Archer Goblin"],
            dir: "Goblins/Archer_Goblin",
            px: 32,
            pw: 32,
            idle: ("Idle", 4, 4),
            walk: ("Walk", 6, 4),
            attack: ("Bow", 7, 4),
            hurt: ("Damage", 4, 4),
            dead: ("Dead", 4, 4),
            body_top: 0.85,
            strike_col: 4,
            foot_px: 6,
        },
        Spec {
            kinds: &["Bomb Goblin"],
            dir: "Goblins/Bomb_Goblin",
            px: 32,
            pw: 32,
            idle: ("Idle_bomb", 4, 4),
            walk: ("Walk_bomb", 6, 4),
            attack: ("Throw_a_bomb", 5, 4),
            hurt: ("Damage", 4, 4),
            dead: ("Dead", 4, 4),
            body_top: 0.85,
            strike_col: 3,
            foot_px: 6,
        },
        myconid(&["Myconid"], "Myconid/Green"),
        myconid(&["Myconid Blue"], "Myconid/Blue"),
        myconid(&["Myconid Pink"], "Myconid/Pink"),
        myconid(&["Myconid Purple"], "Myconid/Purple"),
        myconid(&["Myconid Red"], "Myconid/Red"),
        Spec {
            kinds: &["Venom Bloom"],
            dir: "Venom_Bloom/Purple",
            px: 48,
            pw: 48,
            idle: ("Idle", 3, 1),
            walk: ("Idle", 3, 1),
            attack: ("Attack", 4, 1),
            hurt: ("Damage", 2, 1),
            dead: ("Dead", 5, 1),
            body_top: 0.75,
            strike_col: 2,
            foot_px: 2,
        },
        sprout(&["Blue Sprout Slime"], "Sprout_Slime/Blue"),
        sprout(&["Pink Sprout Slime"], "Sprout_Slime/Pink"),
        sprout(&["Purple Sprout Slime"], "Sprout_Slime/Purple"),
        slime(&["Golden Slime"], "Slimes/Golden/Slime"),
        beast(&["Wolf"], "Wolf", 0.75),
        beast(&["Boar"], "Boar", 0.7),
        beast(&["Hippo"], "Hippo", 0.75),
        Spec { foot_px: 3, ..beast(&["Crow"], "Crow", 0.6) },
        Spec { walk: ("Walk", 6, 4), attack: ("Attack", 6, 4), body_top: 0.9, strike_col: 3, foot_px: 6, ..beast(&["Pirate"], "Pirate", 0.9) },
        Spec { walk: ("Walk", 6, 4), attack: ("Idle", 4, 4), body_top: 0.85, foot_px: 6, ..beast(&["Goblin Shaman"], "Shaman", 0.85) },
        Spec {
            kinds: &["Spike"],
            dir: "Spike",
            px: 32,
            pw: 32,
            idle: ("idle", 4, 4),
            walk: ("idle", 4, 4),
            attack: ("spitting", 5, 4),
            hurt: ("damage", 2, 4),
            dead: ("dead", 5, 4),
            body_top: 0.6,
            strike_col: 2,
            foot_px: 6,
        },
    ]
}

const CROWNED: [(&str, &str); 8] = [
    ("Pink Slime", "Bosses/King_Slime"),
    ("Myconid", "Bosses/Mushroom_Elder"),
    ("Bomb Goblin", "Bosses/Dune_Bomber"),
    ("Spear Goblin", "Bosses/Taiga_Hunter"),
    ("Blue Sprout Slime", "Bosses/Frost_Sprout"),
    ("Pupple Slime", "Bosses/Mountain_Colossus"),
    ("Myconid Red", "Bosses/Red_Matriarch"),
    ("Archer Goblin", "Bosses/Eternal_Archer"),
];
const BOSS_PX: u32 = 48;
const BOSS_LIFT: u32 = 4;

fn boss_specs() -> Vec<Spec> {
    specs()
        .into_iter()
        .filter_map(|s| {
            let (_, dir) = CROWNED.iter().find(|c| s.kinds.contains(&c.0))?;
            Some(Spec { dir, px: BOSS_PX, pw: BOSS_PX, body_top: 0.68, foot_px: s.foot_px + BOSS_LIFT, ..s })
        })
        .collect()
}

pub fn load_mob_anims(
    assets: &AssetServer,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) -> MobAnimLib {
    let mut lib = MobAnimLib::default();
    let mut cache: HashMap<(u32, u32, u32, u32), Handle<TextureAtlasLayout>> = HashMap::new();
    for (spec, boss) in specs().into_iter().map(|s| (s, false)).chain(boss_specs().into_iter().map(|s| (s, true))) {
        let mut clip = |s: Sheet| {
            let layout = cache
                .entry((spec.pw, spec.px, s.1, s.2))
                .or_insert_with(|| {
                    layouts.add(TextureAtlasLayout::from_grid(UVec2::new(spec.pw, spec.px), s.1, s.2, None, None))
                })
                .clone();
            Clip {
                image: assets.load(format!("models/Enemy/{}/{}.png", spec.dir, s.0)),
                layout,
                cols: s.1 as usize,
                rows: s.2 as usize,
            }
        };
        let anims = MobAnims {
            idle: clip(spec.idle),
            walk: clip(spec.walk),
            attack: clip(spec.attack),
            hurt: clip(spec.hurt),
            dead: clip(spec.dead),
            frame_px: spec.px,
            frame_w: spec.pw,
            body_top: spec.body_top,
            strike_col: spec.strike_col,
            foot_px: spec.foot_px,
        };
        for k in spec.kinds {
            if boss { &mut lib.bosses } else { &mut lib.by_kind }.insert(k.to_string(), anims.clone());
        }
    }
    lib
}

pub fn facing_row(d: Vec2) -> usize {
    if d.x.abs() > d.y.abs() * 1.1 {
        if d.x > 0.0 { 2 } else { 3 }
    } else if d.y > 0.0 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_roster_kind_has_an_animation_set() {
        let kinds: Vec<&str> = specs().iter().flat_map(|s| s.kinds.iter().copied()).collect();
        for k in idlecore_core::mob_config::MOB_KINDS.iter() {
            assert!(kinds.contains(&k.name), "{} has no sheets", k.name);
        }
    }

    #[test]
    fn sheet_files_exist_with_the_declared_grid() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models/Enemy");
        for s in specs().into_iter().chain(boss_specs()) {
            for (file, cols, rows) in [s.idle, s.walk, s.attack, s.hurt, s.dead] {
                let path = format!("{root}/{}/{file}.png", s.dir);
                assert!(crate::skins::exists_exact_case(&format!("models/Enemy/{}/{file}.png", s.dir)), "case {path}");
                let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("missing {path}"));
                let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
                let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
                assert_eq!((w, h), (cols * s.pw, rows * s.px), "{path}");
            }
        }
    }

    #[test]
    fn every_region_boss_has_its_own_look() {
        let dressed = boss_specs();
        assert_eq!(dressed.len(), idlecore_core::landmarks::REGIONS.len());
        for r in &idlecore_core::landmarks::REGIONS {
            let boss = dressed.iter().find(|s| s.kinds.contains(&r.boss)).unwrap_or_else(|| panic!("{}", r.boss_name));
            let plain = specs().into_iter().find(|s| s.kinds.contains(&r.boss)).unwrap();
            assert_ne!(boss.dir, plain.dir);
        }
    }

    #[test]
    fn facing_rows() {
        assert_eq!(facing_row(Vec2::new(1.0, 0.2)), 2);
        assert_eq!(facing_row(Vec2::new(-1.0, 0.2)), 3);
        assert_eq!(facing_row(Vec2::new(0.1, 1.0)), 1);
        assert_eq!(facing_row(Vec2::new(0.1, -1.0)), 0);
    }
}
