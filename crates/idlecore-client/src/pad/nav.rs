use bevy::prelude::*;

pub const FIRST_REPEAT: f32 = 0.36;
pub const NEXT_REPEAT: f32 = 0.11;

pub fn curve(stick: Vec2) -> Vec2 {
    const DEAD: f32 = 0.2;
    const FULL: f32 = 0.92;
    let len = stick.length();
    if len <= DEAD {
        return Vec2::ZERO;
    }
    stick / len * ((len - DEAD) / (FULL - DEAD)).min(1.0)
}

pub fn heading(stick: Vec2) -> Option<IVec2> {
    if stick.abs().max_element() < 0.5 {
        return None;
    }
    Some(if stick.x.abs() > stick.y.abs() { IVec2::new(stick.x.signum() as i32, 0) } else { IVec2::new(0, -stick.y.signum() as i32) })
}

#[derive(Default)]
pub struct Repeat {
    dir: Option<IVec2>,
    wait: f32,
}

impl Repeat {
    pub fn step(&mut self, dir: Option<IVec2>, dt: f32) -> Option<IVec2> {
        if dir != self.dir {
            self.dir = dir;
            self.wait = FIRST_REPEAT;
            return dir;
        }
        self.wait -= dt;
        if self.wait > 0.0 {
            return None;
        }
        self.wait = NEXT_REPEAT;
        dir
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub id: Entity,
    pub rect: Rect,
    pub visible: bool,
    pub inner: bool,
    pub list: Option<Entity>,
}

fn gap(a: (f32, f32), b: (f32, f32)) -> f32 {
    (b.0 - a.1).max(a.0 - b.1).max(0.0)
}

pub fn next(spots: &[Spot], from: Spot, dir: IVec2) -> Option<Spot> {
    let d = dir.as_vec2();
    let across = |r: Rect| if dir.x != 0 { (r.min.y, r.max.y) } else { (r.min.x, r.max.x) };
    let along = |r: Rect| if dir.x != 0 { (r.min.x, r.max.x) } else { (r.min.y, r.max.y) };
    let score = |s: &Spot| {
        let off = s.rect.center() - from.rect.center();
        let ahead = off.dot(d);
        let side = (off - d * ahead).length();
        gap(along(from.rect), along(s.rect)) + ahead * 0.1 + gap(across(from.rect), across(s.rect)) * 3.0 + side * 0.25
    };
    spots
        .iter()
        .filter(|s| s.id != from.id && (s.visible || s.list.is_some() && s.list == from.list))
        .filter(|s| {
            let ahead = (s.rect.center() - from.rect.center()).dot(d);
            let (mine, theirs) = (along(from.rect), along(s.rect));
            let overlap = mine.1.min(theirs.1) - mine.0.max(theirs.0);
            ahead > 1.0 && overlap < 0.5 * (mine.1 - mine.0).min(theirs.1 - theirs.0)
        })
        .min_by(|a, b| score(a).total_cmp(&score(b)))
        .copied()
}

pub fn first(spots: &[Spot]) -> Option<Spot> {
    let key = |s: &Spot| (!s.inner, (s.rect.min.y / 8.0).round() as i32, s.rect.min.x as i32);
    spots.iter().filter(|s| s.visible).min_by_key(|s| key(s)).copied()
}

pub fn nearest(spots: &[Spot], at: Vec2) -> Option<Spot> {
    let away = |s: &Spot| at.distance_squared(at.clamp(s.rect.min, s.rect.max)) + at.distance_squared(s.rect.center()) * 0.01;
    spots.iter().filter(|s| s.visible).min_by(|a, b| away(a).total_cmp(&away(b))).copied()
}

pub fn reveal(item: Rect, view: Rect, margin: f32) -> f32 {
    if item.min.y < view.min.y + margin {
        item.min.y - view.min.y - margin
    } else if item.max.y > view.max.y - margin {
        (item.max.y - view.max.y + margin).min(item.min.y - view.min.y - margin)
    } else {
        0.0
    }
}

pub fn assist(me: Vec2, dir: Vec2, manual: bool, reach: f32, mobs: impl Iterator<Item = Vec2>) -> Option<Vec2> {
    const CLOSE: f32 = 7.0;
    let cone: f32 = if manual { 0.35 } else { 1.3 };
    mobs.filter_map(|m| {
        let off = m - me;
        let far = off.length();
        let turn = dir.angle_to(off).abs();
        let ok = far > 0.01 && far <= reach && (turn <= cone || !manual && far <= CLOSE);
        ok.then_some((far * (1.0 + turn), m))
    })
    .min_by(|a, b| a.0.total_cmp(&b.0))
    .map(|(_, m)| m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(i: u32, x: f32, y: f32, w: f32) -> Spot {
        Spot { id: Entity::from_raw_u32(i).unwrap(), rect: Rect::new(x, y, x + w, y + 20.0), visible: true, inner: false, list: None }
    }

    #[test]
    fn a_resting_stick_is_still_and_a_full_push_is_full_speed() {
        assert_eq!(curve(Vec2::new(0.1, -0.1)), Vec2::ZERO);
        assert!((curve(Vec2::X).length() - 1.0).abs() < 1e-5);
        let slow = curve(Vec2::new(0.0, 0.5)).length();
        assert!(slow > 0.2 && slow < 0.6);
        assert_eq!(heading(Vec2::new(0.3, 0.2)), None);
        assert_eq!(heading(Vec2::new(-0.9, 0.4)), Some(IVec2::new(-1, 0)));
        assert_eq!(heading(Vec2::new(0.1, 0.9)), Some(IVec2::new(0, -1)));
    }

    #[test]
    fn holding_a_direction_repeats_after_a_pause() {
        let mut r = Repeat::default();
        let right = Some(IVec2::X);
        assert_eq!(r.step(right, 0.016), right);
        assert_eq!(r.step(right, 0.2), None);
        assert_eq!(r.step(right, 0.2), right);
        assert_eq!(r.step(right, 0.05), None);
        assert_eq!(r.step(right, 0.07), right);
        assert_eq!(r.step(None, 0.016), None);
        assert_eq!(r.step(right, 0.016), right);
    }

    #[test]
    fn a_grid_moves_to_the_straight_neighbour() {
        let grid: Vec<Spot> = (0..9).map(|i| spot(i + 1, (i % 3) as f32 * 30.0, (i / 3) as f32 * 30.0, 20.0)).collect();
        let go = |from: usize, x, y| next(&grid, grid[from], IVec2::new(x, y)).map(|s| s.id);
        assert_eq!(go(4, 1, 0), Some(grid[5].id));
        assert_eq!(go(4, -1, 0), Some(grid[3].id));
        assert_eq!(go(4, 0, -1), Some(grid[1].id));
        assert_eq!(go(4, 0, 1), Some(grid[7].id));
        assert_eq!(go(2, 1, 0), None);
    }

    #[test]
    fn wide_rows_are_reached_from_any_column() {
        let all = [spot(1, 200.0, 0.0, 20.0), spot(2, 0.0, 30.0, 400.0), spot(3, 0.0, 90.0, 20.0)];
        assert_eq!(next(&all, all[0], IVec2::Y).unwrap().id, all[1].id);
        assert_eq!(next(&all, all[1], IVec2::NEG_Y).unwrap().id, all[0].id);
        assert_eq!(next(&all, all[1], IVec2::Y).unwrap().id, all[2].id);
    }

    #[test]
    fn hidden_items_are_only_reached_inside_their_own_list() {
        let list = Entity::from_raw_u32(50);
        let mut all = [spot(1, 0.0, 0.0, 20.0), spot(2, 0.0, 30.0, 20.0), spot(3, 0.0, 60.0, 20.0)];
        all[1].list = list;
        all[2].list = list;
        all[2].visible = false;
        assert_eq!(next(&all, all[1], IVec2::Y).unwrap().id, all[2].id);
        all[1].list = None;
        assert!(next(&all, all[1], IVec2::Y).is_none());
    }

    #[test]
    fn a_screen_opens_on_its_content_and_keeps_the_place_when_rows_change() {
        let mut all = [spot(1, 0.0, 0.0, 20.0), spot(2, 40.0, 50.0, 20.0), spot(3, 0.0, 51.0, 20.0)];
        assert_eq!(first(&all).unwrap().id, all[0].id);
        all[1].inner = true;
        all[2].inner = true;
        assert_eq!(first(&all).unwrap().id, all[2].id);
        assert_eq!(nearest(&all, Vec2::new(48.0, 62.0)).unwrap().id, all[1].id);
        assert!(nearest(&[], Vec2::ZERO).is_none());
    }

    #[test]
    fn scrolling_brings_an_item_fully_into_view() {
        let view = Rect::new(0.0, 100.0, 100.0, 300.0);
        assert_eq!(reveal(Rect::new(0.0, 150.0, 10.0, 170.0), view, 8.0), 0.0);
        assert_eq!(reveal(Rect::new(0.0, 60.0, 10.0, 80.0), view, 8.0), -48.0);
        assert_eq!(reveal(Rect::new(0.0, 320.0, 10.0, 340.0), view, 8.0), 48.0);
        assert_eq!(reveal(Rect::new(0.0, 120.0, 10.0, 900.0), view, 8.0), 12.0);
    }

    #[test]
    fn aim_help_picks_the_enemy_ahead_and_respects_the_stick() {
        let mobs = [Vec2::new(12.0, 1.0), Vec2::new(-9.0, 0.0), Vec2::new(40.0, 0.0)];
        let hit = |dir, manual| assist(Vec2::ZERO, dir, manual, 20.0, mobs.into_iter());
        assert_eq!(hit(Vec2::X, false), Some(mobs[0]));
        assert_eq!(hit(Vec2::NEG_X, true), Some(mobs[1]));
        assert_eq!(hit(Vec2::Y, true), None);
        assert_eq!(assist(Vec2::ZERO, Vec2::X, false, 20.0, [Vec2::new(-5.0, 0.0)].into_iter()), Some(Vec2::new(-5.0, 0.0)));
        assert_eq!(assist(Vec2::ZERO, Vec2::X, true, 20.0, [Vec2::new(-5.0, 0.0)].into_iter()), None);
    }
}
