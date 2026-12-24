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

const FOOT_PX: u32 = 6;
const VIEWS: u32 = 4;
const CLIPS: [&str; 5] = ["Idle", "Walk", "Attack", "Hurt", "Dead"];

struct Spec {
    kind: &'static str,
    dir: &'static str,
    px: u32,
    frames: [u32; 5],
    body_top: f32,
    strike_col: usize,
}

const fn spec(kind: &'static str, dir: &'static str, px: u32, frames: [u32; 5], body_top: f32, strike_col: usize) -> Spec {
    Spec { kind, dir, px, frames, body_top, strike_col }
}

fn sheet_path(dir: &str, clip: &str) -> String {
    format!("models/cf/Mobs/{dir}/{clip}.png")
}

const SPECS: [Spec; 27] = [
    spec("Slime", "Slime_Green", 32, [4, 8, 8, 4, 4], 0.5, 4),
    spec("Blue Slime", "Slime_Blue", 32, [4, 8, 8, 4, 4], 0.5, 4),
    spec("Pink Slime", "Slime_Pink", 32, [4, 8, 8, 4, 4], 0.5, 4),
    spec("Pupple Slime", "Slime_Purple", 32, [4, 8, 8, 4, 4], 0.5, 4),
    spec("Black Slime", "Slime_Black", 32, [4, 8, 8, 4, 4], 0.5, 4),
    spec("Golden Slime", "Slime_Gold", 32, [4, 8, 8, 4, 4], 0.5, 4),
    spec("Big Slime", "Big_Gold", 48, [4, 8, 8, 4, 8], 0.46, 4),
    spec("Giant Slime", "Big_Green", 48, [4, 8, 8, 4, 8], 0.46, 4),
    spec("Spear Goblin", "Goblin_Spear", 48, [4, 6, 6, 2, 4], 0.58, 2),
    spec("Archer Goblin", "Goblin_Archer", 48, [4, 6, 6, 2, 4], 0.52, 1),
    spec("Bomb Goblin", "Goblin_Bomber", 32, [4, 6, 6, 4, 4], 0.75, 2),
    spec("Myconid", "Shroom_Green", 32, [2, 6, 6, 4, 4], 0.69, 2),
    spec("Myconid Blue", "Shroom_Blue", 32, [2, 6, 6, 4, 4], 0.75, 2),
    spec("Myconid Pink", "Shroom_Pink", 32, [2, 6, 6, 4, 4], 0.78, 2),
    spec("Myconid Purple", "Shroom_Purple", 32, [2, 6, 6, 4, 4], 0.78, 2),
    spec("Myconid Red", "Shroom_Red", 32, [2, 6, 6, 4, 4], 0.75, 2),
    spec("Venom Bloom", "Venom_Shroom", 48, [4, 4, 4, 2, 4], 0.77, 2),
    spec("Blue Sprout Slime", "Sprout_Blue", 32, [4, 8, 8, 4, 4], 0.62, 4),
    spec("Pink Sprout Slime", "Sprout_Pink", 32, [4, 8, 8, 4, 4], 0.62, 4),
    spec("Purple Sprout Slime", "Sprout_Purple", 32, [4, 8, 8, 4, 4], 0.62, 4),
    spec("Spike", "Snail", 32, [2, 2, 4, 2, 4], 0.94, 2),
    spec("Wolf", "Skeleton", 32, [6, 6, 6, 4, 4], 0.75, 2),
    spec("Boar", "Boar", 32, [2, 8, 8, 4, 4], 0.75, 4),
    spec("Hippo", "Orc", 64, [6, 6, 6, 4, 4], 0.45, 1),
    spec("Crow", "Vulture", 48, [6, 4, 7, 4, 4], 0.54, 3),
    spec("Pirate", "Raider", 64, [6, 6, 6, 4, 4], 0.52, 2),
    spec("Goblin Shaman", "Goblin_Shaman", 48, [4, 6, 6, 2, 4], 0.56, 3),
];

const BOSSES: [Spec; 8] = [
    spec("Pink Slime", "Boss_King_Slime", 64, [4, 8, 8, 4, 8], 0.39, 4),
    spec("Myconid", "Boss_Elder", 64, [4, 4, 4, 2, 4], 0.8, 2),
    spec("Bomb Goblin", "Boss_Dune", 64, [6, 6, 8, 4, 4], 0.52, 3),
    spec("Spear Goblin", "Boss_Hunter", 64, [6, 6, 8, 4, 4], 0.5, 3),
    spec("Blue Sprout Slime", "Boss_Frost", 64, [4, 8, 8, 4, 8], 0.39, 4),
    spec("Pupple Slime", "Boss_Colossus", 64, [4, 8, 8, 4, 8], 0.39, 4),
    spec("Myconid Red", "Boss_Matriarch", 64, [4, 4, 4, 2, 4], 0.8, 2),
    spec("Archer Goblin", "Boss_Archer", 64, [6, 6, 6, 2, 4], 0.45, 1),
];

pub fn load_mob_anims(
    assets: &AssetServer,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) -> MobAnimLib {
    let mut lib = MobAnimLib::default();
    let mut cache: HashMap<(u32, u32), Handle<TextureAtlasLayout>> = HashMap::new();
    for (spec, boss) in SPECS.iter().map(|s| (s, false)).chain(BOSSES.iter().map(|s| (s, true))) {
        let mut clip = |i: usize| {
            let cols = spec.frames[i];
            let layout = cache.entry((spec.px, cols)).or_insert_with(|| layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(spec.px), cols, VIEWS, None, None))).clone();
            Clip { image: assets.load(sheet_path(spec.dir, CLIPS[i])), layout, cols: cols as usize, rows: VIEWS as usize }
        };
        let anims = MobAnims {
            idle: clip(0),
            walk: clip(1),
            attack: clip(2),
            hurt: clip(3),
            dead: clip(4),
            frame_px: spec.px,
            frame_w: spec.px,
            body_top: spec.body_top,
            strike_col: spec.strike_col,
            foot_px: FOOT_PX,
        };
        if boss { &mut lib.bosses } else { &mut lib.by_kind }.insert(spec.kind.to_string(), anims);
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
        for k in idlecore_core::mob_config::MOB_KINDS.iter() {
            assert!(SPECS.iter().any(|s| s.kind == k.name), "{} has no sheets", k.name);
        }
    }

    #[test]
    fn sheet_files_exist_with_the_declared_grid() {
        for s in SPECS.iter().chain(&BOSSES) {
            for (clip, cols) in CLIPS.iter().zip(s.frames) {
                let path = sheet_path(s.dir, clip);
                assert!(crate::skins::exists_exact_case(&path), "{path}");
                let bytes = std::fs::read(format!("{}/assets/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
                let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
                assert_eq!((side(16), side(20)), (cols * s.px, VIEWS * s.px), "{path}");
            }
            assert!(s.strike_col < s.frames[2] as usize, "{}", s.dir);
            assert!(s.body_top > FOOT_PX as f32 / s.px as f32 && s.body_top <= 1.0, "{}", s.dir);
        }
    }

    #[test]
    fn every_region_boss_has_its_own_look() {
        assert_eq!(BOSSES.len(), idlecore_core::landmarks::REGIONS.len());
        for r in &idlecore_core::landmarks::REGIONS {
            let boss = BOSSES.iter().find(|s| s.kind == r.boss).unwrap_or_else(|| panic!("{}", r.boss_name));
            assert!(SPECS.iter().all(|s| s.dir != boss.dir));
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
