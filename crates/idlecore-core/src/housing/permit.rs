use super::*;
use crate::land::{near_spawn, Hold, Plot, Soil};
use crate::slots::{slot_offset_in_tile, slot_tile};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub piece: &'static Piece,
    pub look: u8,
    pub hold: Hold,
}

pub trait Ground {
    fn block(&self, at: (i32, i32), layer: Layer) -> Option<Placed>;
    fn solid(&self, at: (i32, i32)) -> Option<&'static Piece>;
    fn soil(&self, plot: Plot) -> Soil;
    fn land(&self, plot: Plot) -> Option<Hold>;
    fn tilled(&self, at: (i32, i32)) -> bool;
    fn objects(&self, plot: Plot) -> Vec<((f32, f32), bool)>;
    fn tree(&self, at: (i32, i32)) -> bool;
    fn people(&self) -> Vec<((f64, f64), bool)>;
    fn placed(&self) -> usize;

    fn crowded(&self, at: (i32, i32)) -> bool {
        let n = NEIGHBOR_GAP;
        (-n..=n).any(|dx| {
            (-n..=n).any(|dy| {
                let s = (at.0 + dx, at.1 + dy);
                Layer::ALL.iter().any(|l| self.block(s, *l).is_some_and(|b| b.hold == Hold::Other)) && !self.land(slot_tile(s.0, s.1)).is_some_and(Hold::shared)
            })
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Far,
    Water,
    Village,
    Ancient,
    NoLand,
    OtherLand,
    OtherHouse,
    OtherChest,
    Neighbour,
    Taken,
    Same,
    Room(i32, i32),
    Crop,
    Clutter,
    Tree,
    Person,
    Crowd,
    Wall,
    Support,
    Full,
}

impl Refusal {
    pub fn text(self) -> String {
        match self {
            Refusal::Far => "Longe demais: chegue mais perto".into(),
            Refusal::Water => "Não dá para construir na água".into(),
            Refusal::Village => "Aqui é área da vila: construa mais longe".into(),
            Refusal::Ancient => "Não dá para construir num lugar antigo".into(),
            Refusal::NoLand => "Compre este terreno antes de construir (aba Terreno)".into(),
            Refusal::OtherLand => "Este terreno é de outro jogador".into(),
            Refusal::OtherHouse => "Essa construção é de outro jogador".into(),
            Refusal::OtherChest => "Só o dono mexe neste baú".into(),
            Refusal::Neighbour => "Perto demais da construção de outro jogador".into(),
            Refusal::Taken => "Esse espaço já está ocupado".into(),
            Refusal::Same => "Essa peça já está aqui".into(),
            Refusal::Room(w, d) => format!("Precisa de {w} por {d} espaços livres"),
            Refusal::Crop => "Há uma plantação aqui".into(),
            Refusal::Clutter => "Limpe o terreno primeiro".into(),
            Refusal::Tree => "Corte a árvore primeiro".into(),
            Refusal::Person => "Tem alguém no caminho".into(),
            Refusal::Crowd => "Outro jogador está perto demais".into(),
            Refusal::Wall => "Isso se pendura em uma parede ou janela".into(),
            Refusal::Support => "O telhado precisa de uma parede por perto".into(),
            Refusal::Full => format!("Limite de {MAX_BLOCKS} blocos por jogador"),
        }
    }
}

fn site(at: (i32, i32), soil: Soil) -> Option<Refusal> {
    if soil == Soil::Water {
        return Some(Refusal::Water);
    }
    if crate::villages::no_building(at.0, at.1) || soil == Soil::City || near_spawn(slot_tile(at.0, at.1), crate::earth::resolve_spawn_tile()) {
        return Some(Refusal::Village);
    }
    crate::landmarks::covers(at.0, at.1).then_some(Refusal::Ancient)
}

fn in_the_way(people: &[((f64, f64), bool)], piece: &Piece, at: (i32, i32)) -> Option<Refusal> {
    if !piece.blocks_mob() {
        return None;
    }
    let c = slot_center_global(at.0, at.1);
    let half = f64::from(SLOT_SIZE) * 0.5 + BODY_RADIUS;
    people.iter().find_map(|((x, y), friend)| {
        if piece.blocks_player() && (x - c.0).abs() < half && (y - c.1).abs() < half {
            return Some(Refusal::Person);
        }
        (!friend && slot_gap(slot_at_global(*x, *y), at) <= BYSTANDER_GAP).then_some(Refusal::Crowd)
    })
}

fn clutter(g: &impl Ground, piece: &Piece, at: (i32, i32)) -> Option<Refusal> {
    if g.tilled(at) {
        return Some(Refusal::Crop);
    }
    let (ox, oy) = slot_offset_in_tile(at.0, at.1);
    let near = |o: &(f32, f32)| (o.0 - ox).abs() <= 1.0 && (o.1 - oy).abs() <= 1.0;
    let found = g.objects(slot_tile(at.0, at.1)).into_iter().filter(|(o, _)| near(o)).find_map(|(_, station)| match (station, piece.layer()) {
        (false, _) => Some(Refusal::Clutter),
        (true, Layer::Solid) => Some(Refusal::Taken),
        _ => None,
    });
    found.or_else(|| g.tree(at).then_some(Refusal::Tree))
}

pub fn permit(g: &impl Ground, me: (f64, f64), at: (i32, i32), piece: &Piece, look: u8) -> Result<(), Refusal> {
    let c = slot_center_global(at.0, at.1);
    if (c.0 - me.0).hypot(c.1 - me.1) > REACH {
        return Err(Refusal::Far);
    }
    let layer = piece.layer();
    let cells: Vec<(i32, i32)> = piece.cells(at).collect();
    if let Some(no) = cells.iter().find_map(|c| site(*c, g.soil(slot_tile(c.0, c.1)))) {
        return Err(no);
    }
    let old = g.block(at, layer);
    if let Some(b) = old {
        if !b.hold.shared() {
            return Err(Refusal::OtherHouse);
        }
        if b.piece.id == piece.id && b.look == look {
            return Err(Refusal::Same);
        }
        if b.piece.id == CHEST && b.hold != Hold::Mine {
            return Err(Refusal::OtherChest);
        }
        if !piece.swaps(look, b.piece, b.look) {
            return Err(Refusal::Taken);
        }
    }
    for c in cells.iter().filter(|_| !old.is_some_and(|b| b.hold == Hold::Mine)) {
        match g.land(slot_tile(c.0, c.1)) {
            None => return Err(Refusal::NoLand),
            Some(Hold::Other) => return Err(Refusal::OtherLand),
            _ => {}
        }
    }
    if piece.big() && cells.iter().any(|c| g.block(*c, layer).is_some()) {
        return Err(Refusal::Room(piece.size.0, piece.size.1));
    }
    let people = g.people();
    for c in &cells {
        if g.crowded(*c) {
            return Err(Refusal::Neighbour);
        }
        if let Some(no) = clutter(g, piece, *c).or_else(|| in_the_way(&people, piece, *c)) {
            return Err(no);
        }
    }
    if piece.role == Role::Hang && !g.block(at, Layer::Solid).is_some_and(|b| b.piece.holds_hang()) {
        return Err(Refusal::Wall);
    }
    if piece.role == Role::Roof && !roof_supported(at.0, at.1, |x, y| g.solid((x, y)).is_some_and(Piece::encloses)) {
        return Err(Refusal::Support);
    }
    if old.is_none() && g.placed() + cells.len() > MAX_BLOCKS {
        return Err(Refusal::Full);
    }
    Ok(())
}

pub fn may_remove(piece: &str, hold: Hold, land: Option<Hold>) -> Result<(), Refusal> {
    match hold {
        Hold::Mine => Ok(()),
        _ if split(piece).0 == CHEST => Err(Refusal::OtherChest),
        Hold::Party => Ok(()),
        Hold::Other if land == Some(Hold::Mine) => Ok(()),
        Hold::Other => Err(Refusal::OtherHouse),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct Yard {
        blocks: HashMap<((i32, i32), u8), Placed>,
        land: HashMap<Plot, Hold>,
        soil: Soil,
        tilled: Vec<(i32, i32)>,
        objects: Vec<((f32, f32), bool)>,
        trees: Vec<(i32, i32)>,
        people: Vec<((f64, f64), bool)>,
        placed: usize,
    }

    impl Ground for Yard {
        fn block(&self, at: (i32, i32), layer: Layer) -> Option<Placed> {
            self.blocks.get(&(at, layer as u8)).copied()
        }
        fn solid(&self, at: (i32, i32)) -> Option<&'static Piece> {
            self.block(at, Layer::Solid).map(|b| b.piece)
        }
        fn soil(&self, _: Plot) -> Soil {
            self.soil
        }
        fn land(&self, plot: Plot) -> Option<Hold> {
            self.land.get(&plot).copied()
        }
        fn tilled(&self, at: (i32, i32)) -> bool {
            self.tilled.contains(&at)
        }
        fn objects(&self, _: Plot) -> Vec<((f32, f32), bool)> {
            self.objects.clone()
        }
        fn tree(&self, at: (i32, i32)) -> bool {
            self.trees.contains(&at)
        }
        fn people(&self) -> Vec<((f64, f64), bool)> {
            self.people.clone()
        }
        fn placed(&self) -> usize {
            self.placed
        }
    }

    fn open_field() -> (i32, i32) {
        let s = crate::earth::spawn_tile();
        let ok = |p: Plot| (0..5).all(|x| (0..5).all(|y| crate::land::ground_refusal((p.0 + x, p.1 + y), Soil::Dry).is_none()));
        let p = (20..400).map(|d| (s.0 + d, s.1)).find(|p| ok(*p)).unwrap();
        ((p.0 + 2) * 4, (p.1 + 2) * 4)
    }

    fn yard(hold: Option<Hold>) -> (Yard, (i32, i32)) {
        let s = open_field();
        let (q, r) = slot_tile(s.0, s.1);
        let land = hold.into_iter().flat_map(|h| (-2..=2).flat_map(move |x| (-2..=2).map(move |y| ((q + x, r + y), h)))).collect();
        (Yard { blocks: HashMap::new(), land, soil: Soil::Dry, tilled: vec![], objects: vec![], trees: vec![], people: vec![], placed: 0 }, s)
    }

    fn put(y: &mut Yard, at: (i32, i32), id: &str, hold: Hold) {
        let piece = get(id).unwrap();
        y.blocks.insert((at, piece.layer() as u8), Placed { piece, look: 0, hold });
    }

    fn ask(y: &Yard, at: (i32, i32), id: &str) -> Result<(), Refusal> {
        permit(y, slot_center_global(at.0, at.1), at, get(id).unwrap(), 0)
    }

    #[test]
    fn building_needs_land_of_mine_or_of_my_party() {
        for (hold, want) in [(Some(Hold::Mine), Ok(())), (Some(Hold::Party), Ok(())), (Some(Hold::Other), Err(Refusal::OtherLand)), (None, Err(Refusal::NoLand))] {
            let (y, s) = yard(hold);
            assert_eq!(ask(&y, s, "wall_wood"), want);
        }
    }

    #[test]
    fn a_big_piece_needs_land_under_every_slot() {
        let (mut y, s) = yard(Some(Hold::Mine));
        assert_eq!(ask(&y, (s.0 + 2, s.1), "barn"), Ok(()));
        let (q, r) = slot_tile(s.0, s.1);
        y.land.remove(&(q + 1, r));
        assert_eq!(ask(&y, (s.0 + 2, s.1), "barn"), Err(Refusal::NoLand));
    }

    #[test]
    fn the_ground_itself_can_refuse() {
        let (mut y, s) = yard(Some(Hold::Mine));
        y.soil = Soil::Water;
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Water));
        y.soil = Soil::City;
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Village));
        y.soil = Soil::Dry;
        y.tilled.push(s);
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Crop));
        y.tilled.clear();
        y.trees.push(s);
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Tree));
        y.trees.clear();
        y.objects.push((slot_offset_in_tile(s.0, s.1), false));
        assert_eq!(ask(&y, s, "floor_wood"), Err(Refusal::Clutter));
        y.objects[0].1 = true;
        assert_eq!(ask(&y, s, "floor_wood"), Ok(()));
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Taken));
        let v = &crate::villages::VILLAGES[0];
        y.objects.clear();
        assert_eq!(ask(&y, v.origin, "wall_wood"), Err(Refusal::Village));
        assert_eq!(permit(&y, (0.0, 0.0), s, get("wall_wood").unwrap(), 0), Err(Refusal::Far));
    }

    #[test]
    fn strangers_keep_their_distance_unless_the_land_is_mine() {
        let (mut y, s) = yard(Some(Hold::Mine));
        put(&mut y, (s.0 + NEIGHBOR_GAP, s.1), "wall_wood", Hold::Other);
        assert_eq!(ask(&y, s, "wall_wood"), Ok(()));
        y.land.remove(&slot_tile(s.0 + NEIGHBOR_GAP, s.1));
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Neighbour));
        let (mut y, s) = yard(Some(Hold::Mine));
        let c = slot_center_global(s.0, s.1);
        y.people.push((c, true));
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Person));
        assert_eq!(ask(&y, s, "floor_wood"), Ok(()));
        y.people[0] = (slot_center_global(s.0 + 2, s.1), false);
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Crowd));
    }

    #[test]
    fn chests_of_others_are_never_replaced_or_removed() {
        let (mut y, s) = yard(Some(Hold::Mine));
        put(&mut y, s, CHEST, Hold::Party);
        assert_eq!(ask(&y, s, "table"), Err(Refusal::OtherChest));
        put(&mut y, s, CHEST, Hold::Mine);
        assert_eq!(ask(&y, s, "table"), Ok(()));
        assert_eq!(ask(&y, s, CHEST), Err(Refusal::Same));
        assert_eq!(may_remove(CHEST, Hold::Party, Some(Hold::Mine)), Err(Refusal::OtherChest));
        assert_eq!(may_remove(CHEST, Hold::Other, Some(Hold::Mine)), Err(Refusal::OtherChest));
        assert_eq!(may_remove(CHEST, Hold::Mine, None), Ok(()));
    }

    #[test]
    fn the_party_edits_and_the_land_owner_clears_what_was_left_behind() {
        assert_eq!(may_remove("wall_wood", Hold::Party, None), Ok(()));
        assert_eq!(may_remove("wall_wood", Hold::Other, Some(Hold::Mine)), Ok(()));
        assert_eq!(may_remove("wall_wood", Hold::Other, Some(Hold::Party)), Err(Refusal::OtherHouse));
        assert_eq!(may_remove("wall_wood", Hold::Other, None), Err(Refusal::OtherHouse));
    }

    #[test]
    fn shapes_supports_and_limits_are_checked() {
        let (mut y, s) = yard(Some(Hold::Mine));
        assert_eq!(ask(&y, s, "picture"), Err(Refusal::Wall));
        assert_eq!(ask(&y, s, "roof_wood"), Err(Refusal::Support));
        put(&mut y, (s.0 + 1, s.1), "wall_wood", Hold::Mine);
        assert_eq!(ask(&y, s, "roof_wood"), Ok(()));
        assert_eq!(ask(&y, s, "barn"), Err(Refusal::Room(3, 2)));
        assert_eq!(ask(&y, (s.0 + 1, s.1), "bed"), Err(Refusal::Taken));
        assert_eq!(ask(&y, (s.0 + 1, s.1), "picture"), Ok(()));
        y.placed = MAX_BLOCKS;
        assert_eq!(ask(&y, s, "wall_wood"), Err(Refusal::Full));
        assert_eq!(ask(&y, (s.0 + 1, s.1), "window_wood"), Ok(()));
    }
}
