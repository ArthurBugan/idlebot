use super::*;

pub fn chunk_to_segment_coord(cq: i32, cr: i32, chunks_per_side: i32) -> (i32, i32) {
    let sq = if cq >= 0 { cq / chunks_per_side } else { (cq - chunks_per_side + 1) / chunks_per_side };
    let sr = if cr >= 0 { cr / chunks_per_side } else { (cr - chunks_per_side + 1) / chunks_per_side };
    (sq, sr)
}

pub fn terrain_movement_cost(terrain: TerrainType) -> f32 {
    match terrain {
        TerrainType::Grass => 1.0,
        TerrainType::Grassland => 1.1,
        TerrainType::Forest => 1.5,
        TerrainType::TropicalRainforest => 2.0,
        TerrainType::Taiga => 2.0,
        TerrainType::Desert => 1.5,
        TerrainType::Tundra => 1.2,
        TerrainType::Mountain => 3.0,
        TerrainType::Water => f32::INFINITY,
        TerrainType::City => 0.5,
        TerrainType::Polluted => 0.8,
    }
}

pub fn is_traverseable(cell: &WorldCell) -> bool {
    if cell.water.is_water() {
        return false;
    }
    terrain_movement_cost(cell.terrain).is_finite()
}

pub fn movement_cost_between(a: &WorldCell, b: &WorldCell) -> f32 {
    let ca = terrain_movement_cost(a.terrain);
    let cb = terrain_movement_cost(b.terrain);
    if ca.is_infinite() || cb.is_infinite() {
        return f32::INFINITY;
    }
    (ca + cb) / 2.0
}

pub struct HexPath {
    pub cells: Vec<(i32, i32)>,
    pub cost: f32,
}

pub fn find_path<F>(
    from: (i32, i32),
    to: (i32, i32),
    mut cost_fn: F,
) -> Option<HexPath>
where
    F: FnMut((i32, i32), (i32, i32)) -> f32,
{
    use std::collections::BinaryHeap;

    #[derive(PartialEq)]
    struct Node {
        x: i32,
        y: i32,
        f: f32,
        g: f32,
    }
    impl Eq for Node {}
    impl std::cmp::Ord for Node {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.f.partial_cmp(&other.f).unwrap_or(std::cmp::Ordering::Equal)
        }
    }
    impl std::cmp::PartialOrd for Node {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }

    if from == to {
        return Some(HexPath { cells: vec![from], cost: 0.0 });
    }

    let heuristic = |q: i32, r: i32| {
        let dq = (q - to.0).abs() as f32;
        let dr = (r - to.1).abs() as f32;
        dq.max(dr)
    };

    let mut open = BinaryHeap::new();
    let mut g_scores: HashMap<(i32, i32), f32> = HashMap::new();
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut closed = HashSet::new();

g_scores.insert(from, 0.0);
    open.push(Node {
        x: from.0,
        y: from.1,
        f: heuristic(from.0, from.1),
        g: 0.0,
    });

    let dirs = [
        (1, -1), (0, 1), (-1, 0), (-1, 1), (0, -1), (1, 0),
    ];

    while let Some(current) = open.pop() {
        if closed.contains(&(current.x, current.y)) {
            continue;
        }
        if (current.x, current.y) == to {
            let mut path = Vec::new();
            let mut cur = (current.x, current.y);
            path.push(cur);
            while let Some(&prev) = came_from.get(&cur) {
                path.push(prev);
                cur = prev;
            }
            path.reverse();
            return Some(HexPath { cells: path, cost: current.g });
        }
        closed.insert((current.x, current.y));

        for (dq, dr) in dirs {
            let nq = current.x + dq;
            let nr = current.y + dr;
            let n = (nq, nr);
            if closed.contains(&n) {
                continue;
            }
            let step_cost = cost_fn((current.x, current.y), n);
            if step_cost.is_infinite() {
                continue;
            }
            let tentative = current.g + step_cost;
            let entry = g_scores.entry(n).or_insert(f32::INFINITY);
            if tentative < *entry {
                *entry = tentative;
                came_from.insert(n, (current.x, current.y));
                open.push(Node {
                    x: nq,
                    y: nr,
                    f: tentative + (nq - to.0).abs() as f32 + (nr - to.1).abs() as f32,
                    g: tentative,
                });
            }
        }
    }

    None
}
