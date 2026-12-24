use super::*;

pub(super) static PENDING_ACTION: std::sync::Mutex<Option<AttackAnim>> = std::sync::Mutex::new(None);

pub fn queue_action(anim: AttackAnim) {
    if let Ok(mut p) = PENDING_ACTION.lock() {
        *p = Some(anim);
    }
}

pub fn queue_action_for(label: &str) {
    let anim = match label {
        "mine" | "salvage" => AttackAnim::Pickaxe,
        "chop" => AttackAnim::Axe,
        "gather" | "dig" => AttackAnim::Shovel,
        "till" => AttackAnim::Hoe,
        "harvest" => AttackAnim::Sickle,
        "water" => AttackAnim::Watering,
        "use" => AttackAnim::Heal,
        "read_scroll" => AttackAnim::Learn,
        "cast" => AttackAnim::Cast,
        "forage" | "harvest_tree" | "plant" | "plant_tree" | "plant_grass" | "craft" | "scroll" | "place_station" | "place_block" | "remove_block"
        | "pickup_bench" | "chest_deposit" | "chest_withdraw" | "site_chest" | "purify" | "donate" => AttackAnim::PickUp,
        _ => return,
    };
    queue_action(anim);
}

pub(super) fn take_pending_action() -> Option<AttackAnim> {
    PENDING_ACTION.lock().ok().and_then(|mut p| p.take())
}

impl AttackAnim {
    pub(super) fn action_slot(self) -> Option<usize> {
        Some(match self {
            AttackAnim::Watering => 0,
            AttackAnim::PickUp => 1,
            AttackAnim::Heal => 2,
            AttackAnim::Learn => 3,
            AttackAnim::Hurt => 4,
            AttackAnim::Dead => 5,
            AttackAnim::Cast => 6,
            AttackAnim::FishWait => 7,
            AttackAnim::Caught => 8,
            AttackAnim::Missed => 9,
            _ => return None,
        })
    }

    pub fn big(self) -> bool {
        matches!(self, AttackAnim::PickUp | AttackAnim::Cast | AttackAnim::FishWait | AttackAnim::Caught | AttackAnim::Missed)
    }

    pub fn frame_time(self) -> f32 {
        match self {
            AttackAnim::Watering | AttackAnim::PickUp | AttackAnim::Heal | AttackAnim::Learn => 0.1,
            AttackAnim::Hurt => 0.08,
            AttackAnim::Dead => 0.16,
            AttackAnim::Cast => 0.055,
            AttackAnim::FishWait => 0.2,
            AttackAnim::Caught | AttackAnim::Missed => 0.16,
            _ => ATTACK_FRAME_TIME,
        }
    }

    pub fn pace(self, span: f32, frames: usize) -> f32 {
        if span > 0.0 { swing_frame_time(span, frames) } else { self.frame_time() }
    }

    pub fn loops(self) -> bool {
        matches!(self, AttackAnim::FishWait)
    }

    pub fn of_weapon(core_anim: idlecore_core::player_combat::WeaponAnim) -> Self {
        use idlecore_core::player_combat::WeaponAnim as W;
        match core_anim {
            W::Sword => AttackAnim::Sword,
            W::Bow => AttackAnim::Bow,
            W::Axe => AttackAnim::Axe,
            W::Sickle => AttackAnim::Sickle,
            W::Pickaxe => AttackAnim::Pickaxe,
            W::Hoe => AttackAnim::Hoe,
            W::Shovel => AttackAnim::Shovel,
            W::Fists => AttackAnim::Fists,
        }
    }

    pub fn frames_of(self, c: &IsoCharacter) -> &Vec<Handle<Image>> {
        if let Some(i) = self.action_slot() {
            return &c.actions[i];
        }
        match self {
            AttackAnim::Sword => &c.sword,
            AttackAnim::Bow => &c.bow,
            AttackAnim::Axe => &c.axe,
            AttackAnim::Sickle => &c.sickle,
            AttackAnim::Pickaxe => &c.pickaxe,
            AttackAnim::Hoe => &c.hoe,
            AttackAnim::Shovel => &c.shovel,
            _ => &c.fists,
        }
    }

    pub fn per_dir(self, c: &IsoCharacter) -> usize {
        self.frames_of(c).len() / DIRECTIONS
    }
}
