use super::*;
use crate::action_combat::{biome_roster, mob_profile, AI_RECOVER, AI_WINDUP};
use crate::mob_config::MOB_KINDS;

const DT: f64 = TICK_MS as f64 / 1000.0;

struct Sim {
    state: u8,
    mind: Mind,
    kind: &'static str,
    id: u64,
    level: u32,
    me: (f64, f64),
    hp: f32,
    strikes: Vec<u64>,
    path: Vec<(f64, f64)>,
}

fn sim(kind: &'static str, me: (f64, f64)) -> Sim {
    Sim { state: AI_CHASE, mind: Mind { home: me, ..Default::default() }, kind, id: 2, level: 20, me, hp: 1.0, strikes: vec![], path: vec![] }
}

impl Sim {
    fn step(&mut self, now: u64, foe: Option<Foe>, slot: f64, token: bool) -> Act {
        let p = mob_profile(self.kind);
        let f = family(self.kind);
        let v = View {
            now_ms: now,
            id: self.id,
            family: f,
            wits: wits(self.level, false),
            elite: false,
            hp_frac: self.hp,
            me: self.me,
            speed: p.speed as f64,
            trigger: p.attack.trigger_range as f64,
            leash: p.leash as f64,
            foe,
            slot,
            token,
        };
        let act = if matches!(self.state, AI_WINDUP | AI_RECOVER) {
            if now >= self.mind.state_ms {
                self.state = if self.state == AI_WINDUP { AI_RECOVER } else { AI_CHASE };
                self.mind.state_ms = now + p.attack.recover_ms;
                self.mind.rest_until_ms = now + p.attack.recover_ms + rest_ms(f, 2);
            }
            Act::Hold
        } else {
            let (s, a) = decide(self.state, &v, &mut self.mind);
            self.state = s;
            a
        };
        match act {
            Act::Go { to, speed } => {
                let d = dist(self.me, to);
                let u = unit(self.me, to);
                let s = (speed * DT).min(d);
                self.me = (self.me.0 + u.0 * s, self.me.1 + u.1 * s);
            }
            Act::Strike => {
                self.strikes.push(now);
                self.state = AI_WINDUP;
                self.mind.state_ms = now + p.attack.windup_ms;
            }
            _ => {}
        }
        self.path.push(self.me);
        act
    }
}

fn seen(at: (f64, f64)) -> Option<Foe> {
    Some(Foe { at, sees: true, hears: true })
}

fn run(s: &mut Sim, ticks: u64, foe: (f64, f64), token: bool) {
    for i in 0..ticks {
        s.step(1000 + i * TICK_MS, seen(foe), 0.0, token);
    }
}

#[test]
fn every_roster_enemy_has_a_family_and_reaches_its_target() {
    use crate::earth::Biome::*;
    let mut found = std::collections::HashSet::new();
    for b in [Forest, Taiga, Rainforest, Desert, Tundra, Mountain, City, Grassland, PolarIce] {
        found.extend(biome_roster(b).iter().map(|k| family(k)));
    }
    assert_eq!(found.len(), 10, "{found:?}");
    for k in MOB_KINDS.iter().filter(|k| family(k.name) != Family::Runner) {
        let near = mob_profile(k.name).attack.trigger_range as f64 * 0.8;
        let mut s = sim(k.name, (if family(k.name) == Family::Turret { near.min(12.0) } else { 18.0 }, 0.0));
        run(&mut s, 120, (0.0, 0.0), true);
        assert!(s.strikes.len() >= 3, "{} struck {} times", k.name, s.strikes.len());
    }
}

#[test]
fn slimes_hop_then_pause() {
    let mut s = sim("Slime", (20.0, 0.0));
    run(&mut s, 8, (0.0, 0.0), true);
    let moved: Vec<bool> = std::iter::once((20.0, 0.0)).chain(s.path.iter().copied()).collect::<Vec<_>>().windows(2).map(|w| dist(w[0], w[1]) > 0.1).collect();
    assert_eq!(moved.iter().filter(|m| **m).count(), 4, "{moved:?}");
    assert!(moved.windows(2).any(|w| !w[0] && !w[1]) && moved.windows(2).any(|w| w[0] && w[1]));
}

#[test]
fn archers_back_off_and_never_shoot_blind() {
    let mut s = sim("Archer Goblin", (3.0, 0.0));
    run(&mut s, 40, (0.0, 0.0), false);
    assert!(dist(s.me, (0.0, 0.0)) > 8.0, "{:?}", s.me);
    assert!(s.strikes.is_empty());
    let mut s = sim("Archer Goblin", (12.0, 0.0));
    for i in 0..12 {
        s.step(1000 + i * TICK_MS, Some(Foe { at: (0.0, 0.0), sees: false, hears: true }), 0.0, true);
    }
    assert!(s.strikes.is_empty());
    assert!(dist(s.me, (0.0, 0.0)) < 11.0, "closes in to see again");
}

#[test]
fn spears_keep_their_distance_while_they_wait() {
    let mut s = sim("Spear Goblin", (12.0, 0.0));
    run(&mut s, 60, (0.0, 0.0), false);
    let tail = &s.path[20..];
    assert!(tail.iter().all(|p| (6.0..12.0).contains(&dist(*p, (0.0, 0.0)))), "{tail:?}");
}

#[test]
fn bombers_run_after_throwing() {
    let mut s = sim("Bomb Goblin", (10.0, 0.0));
    s.mind.rest_until_ms = 60_000;
    let start = dist(s.me, (4.0, 0.0));
    run(&mut s, 8, (4.0, 0.0), true);
    assert!(dist(s.me, (4.0, 0.0)) > start + 2.0);
}

#[test]
fn mushrooms_do_not_leave_their_ground() {
    let mut s = sim("Myconid", (0.0, 0.0));
    for i in 0..160u64 {
        let foe = (4.0 + i as f64 * 1.5, 0.0);
        s.step(1000 + i * TICK_MS, seen(foe), 0.0, true);
    }
    assert!(s.path.iter().all(|p| dist(*p, (0.0, 0.0)) <= HOLD_GROUND + 6.0));
    assert!(matches!(s.state, AI_RETURN | AI_IDLE));
}

#[test]
fn ambushers_only_notice_what_is_close() {
    let far = senses(22.0, Family::Hopper, false, 1.0);
    let hid = senses(22.0, Family::Ambusher, false, 1.0);
    assert!(hid.sight < far.sight / 2.0);
    assert_eq!(notice(hid, 15.0, true, true), Notice::Nothing);
    assert_eq!(notice(hid, 8.0, true, false), Notice::Seen);
}

#[test]
fn walls_block_sight_but_not_loud_noises() {
    let s = senses(22.0, Family::Lancer, false, 1.0);
    assert_eq!(notice(s, 20.0, true, false), Notice::Seen);
    assert_eq!(notice(s, 14.0, false, false), Notice::Nothing);
    assert_eq!(notice(s, 14.0, false, true), Notice::Heard);
    assert_eq!(notice(s, 6.0, false, false), Notice::Heard);
}

#[test]
fn a_hidden_target_is_searched_for_then_forgotten() {
    let mut s = sim("Spear Goblin", (0.0, 0.0));
    s.step(1000, seen((15.0, 0.0)), 0.0, true);
    let gone = Some(Foe { at: (15.0, 0.0), sees: false, hears: false });
    let mut now = 1000;
    let mut states = vec![];
    let mut settled = false;
    while now < 60_000 && !settled {
        now += TICK_MS;
        let foe = if s.state == AI_SEARCH { Some(Foe { at: (90.0, 0.0), sees: false, hears: false }) } else { gone };
        settled = s.step(now, foe, 0.0, true) == Act::Settle;
        if states.last() != Some(&s.state) {
            states.push(s.state);
        }
    }
    assert_eq!(states, vec![AI_CHASE, AI_SEARCH, AI_RETURN, AI_IDLE]);
    assert!(s.path.iter().any(|p| dist(*p, (15.0, 0.0)) < 4.0), "went to look at the last known place");
    assert!(dist(s.me, (0.0, 0.0)) <= HOME_REACH);
    assert!(s.mind.calm_until_ms > 0);
}

#[test]
fn a_target_that_cannot_be_reached_is_given_up() {
    let mut s = sim("Slime", (0.0, 0.0));
    s.mind.walled_ms = 1000;
    s.step(1000 + SIEGE_MS - 1, seen((6.0, 0.0)), 0.0, false);
    assert_eq!(s.state, AI_CHASE);
    s.step(1000 + SIEGE_MS, seen((6.0, 0.0)), 0.0, false);
    assert_eq!(s.state, AI_RETURN);
}

#[test]
fn dragging_an_enemy_away_sends_it_home_to_heal() {
    let mut s = sim("Slime", (0.0, 0.0));
    s.hp = 0.3;
    for i in 0..400u64 {
        let foe = (s.me.0 + 9.0, 0.0);
        s.step(1000 + i * TICK_MS, seen(foe), 0.0, true);
        if s.state == AI_RETURN {
            break;
        }
    }
    assert_eq!(s.state, AI_RETURN);
    assert!(s.me.0 <= 60.0 + 4.0);
    s.me = (1.0, 0.0);
    assert_eq!(s.step(200_000 - 1, None, 0.0, true), Act::Settle, "never stuck on the way back");
}

#[test]
fn hurt_goblins_flee_once_and_beginners_enemies_never_do() {
    let mut s = sim("Archer Goblin", (8.0, 0.0));
    s.hp = 0.2;
    s.step(1000, seen((0.0, 0.0)), 0.0, true);
    assert_eq!(s.state, AI_FLEE);
    run(&mut s, 14, (0.0, 0.0), false);
    assert_eq!(s.state, AI_CHASE);
    assert!(s.mind.fled);
    let mut easy = sim("Archer Goblin", (8.0, 0.0));
    easy.level = 3;
    easy.hp = 0.2;
    easy.step(1000, seen((0.0, 0.0)), 0.0, true);
    assert_ne!(easy.state, AI_FLEE);
}

#[test]
fn harder_enemies_are_smarter_not_just_stronger() {
    assert_eq!(attack_tokens(1), 1);
    assert!(attack_tokens(10) < attack_tokens(40));
    for f in [Family::Hopper, Family::Lancer, Family::Archer, Family::Ambusher] {
        assert!((0..4u8).all(|w| rest_ms(f, w) > rest_ms(f, w + 1)));
    }
    assert_eq!(wits(1, false), 0);
    assert!(wits(20, true) > wits(20, false));
}

#[test]
fn packs_surround_instead_of_stacking() {
    for n in 2..=8usize {
        let start: Vec<f64> = (0..n).map(|i| 3.1 + i as f64 * 0.01).collect();
        let out = spread(&start);
        let want = (TAU / n as f64).min(PI * 0.55) * 0.8;
        for i in 0..n {
            for j in 0..i {
                assert!(wrap(out[i] - out[j]).abs() >= want, "{n}: {out:?}");
            }
        }
    }
    let apart = [0.0, 2.0, -2.0];
    assert!(spread(&apart).iter().zip(apart).all(|(a, b)| (a - b).abs() < 1e-9));
    assert_eq!(spread(&[1.0]), vec![1.0]);
}

#[test]
fn targets_change_for_a_reason() {
    let r = |dist, hits, current| Rival { dist, hits, current };
    assert_eq!(pick_rival(&[], 20.0), None);
    assert_eq!(pick_rival(&[r(9.0, 0, false), r(5.0, 0, false)], 20.0), Some(1));
    assert_eq!(pick_rival(&[r(9.0, 0, true), r(5.0, 0, false)], 20.0), Some(0), "keeps its target for a small gain");
    assert_eq!(pick_rival(&[r(5.0, 1, true), r(9.0, 12, false)], 20.0), Some(1), "turns to whoever hurts it most");
    let turns: std::collections::HashSet<u64> = (0..12u64).map(|id| (0..12).find(|k| retarget_due(id, k * TICK_MS)).unwrap()).collect();
    assert_eq!(turns.len(), 12, "a pack does not switch all at once");
}

#[test]
fn no_attack_starts_outside_the_default_view() {
    assert!(on_screen((0.0, 0.0), (17.0, 3.0)));
    assert!(!on_screen((0.0, 0.0), (3.0, 17.0)));
    let mut s = sim("Archer Goblin", (0.0, 17.5));
    s.step(1000, seen((0.0, 0.0)), 0.0, true);
    assert!(s.strikes.is_empty());
}

#[test]
fn nobody_outruns_a_walking_player_for_long() {
    for k in MOB_KINDS.iter() {
        let f = family(k.name);
        let avg = (0..20).map(|i| hop_pace(f, 0, i * TICK_MS)).sum::<f64>() / 20.0;
        assert!(avg <= 1.05);
        assert!(mob_profile(k.name).speed as f64 * avg * 1.2 <= crate::player::BASE_SPEED as f64, "{}", k.name);
    }
}

#[test]
fn wolves_circle_while_they_wait_their_turn() {
    let mut s = sim("Wolf", (10.0, 0.0));
    run(&mut s, 60, (0.0, 0.0), false);
    assert!(s.strikes.is_empty());
    let tail = &s.path[20..];
    assert!(tail.iter().all(|p| (5.5..13.0).contains(&dist(*p, (0.0, 0.0)))), "{tail:?}");
    assert!(tail.iter().any(|p| p.0 < 0.0) || tail.iter().any(|p| p.1.abs() > 5.0), "{tail:?}");
}

#[test]
fn a_charger_stands_winded_after_the_rush() {
    let mut s = sim("Boar", (8.0, 0.0));
    s.mind.rest_until_ms = 5000;
    assert_eq!(s.step(1000, seen((0.0, 0.0)), 0.0, true), Act::Hold);
    assert_eq!(s.step(6000, seen((0.0, 0.0)), 0.0, true), Act::Strike);
}

#[test]
fn the_golden_slime_only_runs() {
    let mut s = sim("Golden Slime", (6.0, 0.0));
    run(&mut s, 30, (0.0, 0.0), true);
    assert!(s.strikes.is_empty());
    assert!(dist(s.me, (0.0, 0.0)) > 15.0, "{:?}", s.me);
}

#[test]
fn shamans_mend_the_wounded_but_never_the_dead() {
    assert_eq!(mended(0, 100, false), 0);
    assert_eq!(mended(50, 100, false), 54);
    assert_eq!(mended(50, 100, true), 51);
    assert_eq!(mended(99, 100, false), 100);
    assert_eq!(mended(1, 10, false), 2);
    assert!(mends(AI_CHASE) && !mends(AI_IDLE) && !mends(AI_RETURN));
}
