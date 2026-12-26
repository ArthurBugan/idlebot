#[derive(Clone, Copy, Debug)]
pub struct SquareCurve {
    pub max_level: u32,
    pub xp_per_level_sq: u64,
}

impl SquareCurve {
    pub const fn new(max_level: u32, xp_per_level_sq: u64) -> Self {
        Self { max_level, xp_per_level_sq }
    }

    pub fn xp_for_level(self, level: u32) -> u64 {
        let l = level.min(self.max_level) as u64;
        self.xp_per_level_sq * l * l
    }

    pub fn level_for(self, xp: u64) -> u32 {
        let mut level = 0;
        while level < self.max_level && xp >= self.xp_for_level(level + 1) {
            level += 1;
        }
        level
    }

    pub fn progress(self, xp: u64) -> f32 {
        let level = self.level_for(xp);
        if level >= self.max_level {
            return 1.0;
        }
        let lo = self.xp_for_level(level);
        let hi = self.xp_for_level(level + 1);
        ((xp - lo) as f32 / (hi - lo) as f32).clamp(0.0, 1.0)
    }
}
