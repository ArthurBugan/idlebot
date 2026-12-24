use idlecore_core::housing as hs;
use idlecore_core::makers as mk;

pub type Rgb = [u8; 3];
type Rect = [i32; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub path: &'static str,
    pub rect: Rect,
    pub at: Option<(i32, i32)>,
}

const PART_1: &str = "models/Objects/Interior/Part_1_copiar.png";
const PART_9: &str = "models/Objects/Interior/Part_9_copiar.png";
const PART_10: &str = "models/Objects/Interior/Part_10_copiar.png";
const PART_11: &str = "models/Objects/Interior/Part_11_copiar.png";
const BEDS: &str = "models/Objects/Interior/Beds.png";
const TABLES: &str = "models/Objects/Interior/Tables_and_desks.png";
const CHAIRS: &str = "models/Objects/Interior/Chairs.png";
const CLOSET: &str = "models/Objects/Interior/Closet.png";
const OTHERS: &str = "models/Objects/Interior/Others.png";
const FIREPLACES: &str = "models/Objects/Interior/Fireplace.png";
const SOFAS: &str = "models/Objects/Interior/Sofa_and_armchair.png";
const DRESSERS: &str = "models/Objects/Interior/Dressers.png";
const CATS: &str = "models/Objects/Interior/cats_furniture.png";
const XMAS: &str = "models/Objects/Interior/Xmas.png";
const SMITH: &str = "models/Objects/Interior/Blacksmith.png";
const CANDLES: [&str; 3] = ["models/Objects/Interior/Candle_2.png", "models/Objects/Interior/Candle_1.png", "models/Objects/Interior/Candle_3.png"];
const CURTAINS: &str = "models/Objects/Interior/Doors,_windows_and_curtains.png";
const OPENINGS: &str = "models/Objects/Exterior/Houses/Door,_windows,_and_chimney/Door,_windows,_and_chimney.png";
const DOORS: &str = "models/Objects/Exterior/Houses/Door,_windows,_and_chimney/Door.png";
const MAILBOX: &str = "models/Objects/Exterior/Mailbox.png";
const STREET_LAMP: &str = "models/Objects/Exterior/Street_Lamp.png";
const STREET_LAMP_2: &str = "models/Objects/Exterior/Street_Lamp_2.png";
const CLOTHESLINE: &str = "models/Objects/Exterior/Village_Clotheslines.png";
const SWING: &str = "models/Objects/Exterior/Swing.png";
const WELL: &str = "models/Objects/Exterior/Well.png";
const BENCH: &str = "models/Objects/Exterior/Beach/Wooden_Bench.png";
const LOUNGE: &str = "models/Objects/Exterior/Beach/Lounge_Chair.png";
const UMBRELLA: &str = "models/Objects/Exterior/Beach/Beach_Umbrella.png";
const GRILL: &str = "models/Objects/Exterior/Beach/Grill.png";
const STALL: &str = "models/Objects/Exterior/Beach/Tent.png";
const SCARECROW: &str = "models/Objects/Exterior/Scarescrow.png";
const SNOWMAN: &str = "models/Objects/Exterior/Snowman.png";
const BIRDHOUSE: &str = "models/Objects/Exterior/Birdhouse.png";
const DOG_HOUSE: &str = "models/Objects/Exterior/Houses/dog_house.png";
const HAY: &str = "models/Objects/Exterior/Hay_Bales.png";
const BARRELS: &str = "models/Objects/Exterior/Village_Barrels.png";
const BARREL_PILE: &str = "models/Objects/Exterior/Stacked_Barrels.png";
const SIGNS: &str = "models/Objects/Exterior/Village_Signs.png";
const WATER_TOWER: &str = "models/Objects/Exterior/water_box.png";
const BARN: &str = "models/Objects/Exterior/Houses/Farm_Buildings/Barn/Barn.png";
const COOP: &str = "models/Objects/Exterior/Houses/Farm_Buildings/Chicken_Coop/Chicken_Coop.png";
const GREENHOUSE: &str = "models/Objects/Exterior/Houses/Farm_Buildings/Greenhouse/Greenhouse.png";
const MILL: &str = "models/Objects/Exterior/Houses/Farm_Buildings/Mill/Mill.png";
const SILO: &str = "models/Objects/Exterior/Houses/Farm_Buildings/Silo/Silo.png";
const STABLE: &str = "models/Objects/Exterior/Houses/Farm_Buildings/Stable/Stable.png";
const BEEHIVE: &str = "models/Objects/Work_Benches/Beehive.png";
const PRESS: &str = "models/Objects/Work_Benches/Cheese_Press.png";
const CHURN: &str = "models/Objects/Work_Benches/Butter_Churn.png";
const JAM: &str = "models/Objects/Work_Benches/Jam_Maker.png";
const LOOM: &str = "models/Objects/Work_Benches/Tear.png";
const ALCHEMY: &str = "models/Objects/Work_Benches/Alchemy_Table.png";
pub const FLOORS: &str = "models/Tileset/Tileset_House.png";

const KITCHENS: [i32; 4] = [0, 192, 352, 544];

const PLANTS: [Rect; 13] = [
    [65, 158, 14, 16], [19, 145, 8, 14], [35, 145, 8, 14], [49, 144, 9, 15], [1, 160, 11, 15], [16, 162, 11, 13], [51, 164, 8, 12],
    [80, 158, 15, 16], [65, 177, 15, 14], [81, 177, 15, 14], [96, 154, 16, 20], [112, 154, 16, 20], [128, 154, 16, 20],
];

fn grid(look: i32, wide: i32) -> (i32, i32) {
    (look % wide, look / wide)
}

fn spot(id: &str, look: u8) -> Option<(&'static str, Rect)> {
    let n = i32::from(look);
    let i = usize::from(look);
    let (path, rect): (&'static str, Rect) = match id {
        hs::BED => (BEDS, [grid(n, 6).0 * 64, grid(n, 6).1 * 48, 32, 40]),
        "bed_double" => (BEDS, [grid(n, 4).0 * 96, [264, 312, 360].get(i / 4).copied()?, 48, 40]),
        "table" if n < 6 => (TABLES, [32 * n, 224, 32, 32]),
        "table" => (TABLES, [32 * (n - 6), 288, 32, 32]),
        "table_long" => (TABLES, [224, 224 + 32 * n, 64, 31]),
        "desk" => (TABLES, [0, *[192, 0, 32, 64, 96, 128, 160].get(i)?, 32, 30]),
        hs::CHAIR if n < 6 => (CHAIRS, [192, 32 * (n - 1) + 8, 16, 24]),
        hs::CHAIR => (CHAIRS, [256, 32 * (n - 6) + 8, 16, 24]),
        "stool" => (TABLES, [192, 366, 14, 16]),
        "bookshelf" => (OTHERS, *[[0, 40, 32, 44], [38, 40, 36, 44], [80, 40, 32, 44]].get(i)?),
        "wardrobe" if n == 0 => (CLOSET, [0, 288, 32, 48]),
        "wardrobe" if n < 7 => (CLOSET, [112 * (n - 1), 0, 32, 48]),
        "wardrobe" => (CLOSET, [112 * (n - 6), 288, 32, 48]),
        "wardrobe_big" if n == 0 => (CLOSET, [66, 288, 40, 48]),
        "wardrobe_big" if n < 7 => (CLOSET, [112 * (n - 1) + 66, 0, 40, 48]),
        "wardrobe_big" => (CLOSET, [112 * (n - 6) + 66, 288, 40, 48]),
        "dresser" => (DRESSERS, [32 * n, 88, 32, 24]),
        "nightstand" => (DRESSERS, [64 * n, 6, 16, 20]),
        hs::FIREPLACE if n < 7 => (FIREPLACES, [32 * (n + 1), 0, 32, 48]),
        hs::FIREPLACE => (FIREPLACES, *[[0, 58, 32, 54], [64, 80, 32, 32], [160, 80, 32, 32]].get(i - 7)?),
        "counter" => (PART_9, [KITCHENS.get(i)? + 16, 32, 16, 16]),
        "drawers" => (PART_9, [KITCHENS.get(i)? + 16, 16, 16, 16]),
        "sink" => (PART_9, [KITCHENS.get(i)? + 48, 77, 16, 19]),
        "stove" => (PART_9, [128, 93, 16, 19]),
        "fridge" => (PART_9, [128 + 16 * n, 20, 16, 28]),
        "bathtub" => (PART_10, *[[4, 41, 28, 22], [36, 38, 28, 26], [6, 0, 22, 32]].get(i)?),
        "shower" => (PART_10, *[[0, 96, 32, 32], [32, 96, 32, 32], [64, 160, 32, 32], [96, 160, 32, 32]].get(i)?),
        "toilet" => (PART_10, *[[64, 9, 16, 22], [128, 9, 16, 22], [192, 9, 16, 22], [64, 42, 16, 22]].get(i)?),
        "washbasin" => (PART_10, *[[112, 77, 16, 19], [64, 77, 16, 19]].get(i)?),
        "washer" => (PART_10, *[[240, 109, 16, 19], [208, 99, 16, 29]].get(i)?),
        "towel_rack" => (PART_10, [64 + 16 * n, 118, 16, 26]),
        "ironing_board" => (PART_10, [133 + 32 * n, 171, 22, 20]),
        "plant" => (PART_1, *PLANTS.get(i)?),
        "lamp_tall" => (PART_1, [81 + 16 * n, 42, 11, 21]),
        "lamp_small" if n < 4 => (PART_1, [81 + 16 * n, 16, 11, 15]),
        "lamp_small" => (PART_1, *[[66, 3, 11, 11], [114, 3, 9, 12]].get(i - 4)?),
        "candles" => (CANDLES.get(i)?, [0, 0, 16, 32]),
        "picture" => (PART_1, *[[37, 0, 20, 15], [0, 20, 16, 11], [18, 17, 12, 14], [50, 17, 12, 14], [64, 20, 16, 11], [1, 35, 13, 12], [19, 38, 11, 9]].get(i)?),
        "wall_clock" => (PART_1, [161, 2, 13, 13]),
        "wall_mirror" => (PART_1, *[[1, 66, 14, 13], [17, 66, 14, 13], [33, 64, 14, 16], [50, 64, 14, 16]].get(i)?),
        "wall_weapons" => (SMITH, *[[6, 41, 19, 15], [38, 40, 21, 16], [88, 72, 18, 16], [66, 40, 21, 16]].get(i)?),
        "curtain" if n < 5 => (CURTAINS, [48 * n, 14, 16, 18]),
        "curtain" if n < 10 => (CURTAINS, [48 * (n - 5), 46, 16, 18]),
        "curtain" => (CURTAINS, *[[32, 74, 16, 21], [64, 106, 16, 21], [128, 106, 16, 21]].get(i - 10)?),
        "easel" => (PART_1, [145, 40, 13, 23]),
        "teddy" => (PART_1, *[[130, 97, 13, 15], [146, 99, 11, 12], [152, 74, 17, 21]].get(i)?),
        "books" => (PART_1, *[[180, 14, 9, 17], [196, 11, 9, 20]].get(i)?),
        "violin" => (PART_1, [115, 123, 9, 20]),
        "cat_bed" => (CATS, [99, 11 + 32 * n, 24, 20]),
        "cat_house" => (CATS, [166, 10 + 32 * n, 19, 21]),
        "gift" => (XMAS, *[[83, 34, 11, 14], [115, 34, 11, 14], [147, 34, 11, 14], [83, 66, 11, 14], [115, 66, 11, 14], [147, 82, 11, 14]].get(i)?),
        "mailbox" => (MAILBOX, [5 + 16 * n, 14, 10, 17]),
        "street_lamp" if n == 0 => (STREET_LAMP_2, [16, 0, 16, 48]),
        "street_lamp" => (STREET_LAMP, [36, 1, 25, 37]),
        "clothesline" => (CLOTHESLINE, [grid(n, 4).0 * 48, grid(n, 4).1 * 32, 48, 32]),
        "swing" => (SWING, [7 + 64 * grid(n, 2).0, 8 + 48 * grid(n, 2).1, 49, 32]),
        "well" => (WELL, [0, 10, 28, 38]),
        "bench" => (BENCH, [37, 7, 22, 17]),
        "lounge_chair" => (LOUNGE, [7 + 32 * n, 2, 20, 29]),
        "umbrella" => (UMBRELLA, [32 * grid(n, 3).0, 32 * grid(n, 3).1, 32, 32]),
        "grill" if n < 4 => (GRILL, [96 * grid(n, 2).0, 32 * grid(n, 2).1, 32, 32]),
        "grill" => (GRILL, [96 * grid(n - 4, 2).0 + 32, 32 * grid(n - 4, 2).1, 32, 32]),
        "stall" => (STALL, [4 + 48 * n, 52, 40, 40]),
        "scarecrow" => (SCARECROW, [32 * n, 0, 32, 32]),
        "snowman" => (SNOWMAN, [16 * n, 0, 16, 32]),
        "birdhouse" => (BIRDHOUSE, [4 + 16 * n, 10, 9, 21]),
        "dog_house" if n < 2 => (DOG_HOUSE, [7 + 48 * n, 2, 34, 42]),
        "dog_house" => (DOG_HOUSE, [48 * n - 41, 2, 34, 42]),
        "hay" => (HAY, *[[0, 0, 16, 16], [16, 0, 16, 16], [65, 0, 15, 16]].get(i)?),
        "barrel" => (BARRELS, [32 * n, 0, 32, 32]),
        "barrel_pile" => (BARREL_PILE, [2, 5, 43, 38]),
        "signpost" => (SIGNS, *[[0, 0, 32, 32], [128, 0, 32, 32], [64, 0, 32, 32]].get(i)?),
        "water_tower" => (WATER_TOWER, [1, 2, 30, 69]),
        mk::BARN => (BARN, [7, 4 + 96 * n, 78, 76]),
        mk::COOP => (COOP, *[[13, 2, 55, 78], [13, 82, 55, 78]].get(i)?),
        mk::STABLE => (STABLE, *[[24, 10, 76, 54], [26, 153, 72, 55]].get(i)?),
        mk::SILO => (SILO, [5 + 48 * n, 6, 39, 73]),
        mk::GREENHOUSE => (GREENHOUSE, [15, 7, 60, 81]),
        mk::MILL => (MILL, [7, 7, 66, 89]),
        mk::BEEHIVE => (BEEHIVE, [0, 0, 16, 32]),
        mk::PRESS => (PRESS, [0, 0, 32, 32]),
        mk::CHURN => (CHURN, [0, 0, 32, 32]),
        mk::JAM => (JAM, [0, 0, 32, 32]),
        mk::LOOM => (LOOM, [0, 0, 32, 32]),
        mk::ALCHEMY => (ALCHEMY, [0, 0, 32, 32]),
        "piano" => (OTHERS, [33 * n, 80, 32, 32]),
        "mirror" => (OTHERS, [16 * n, 0, 16, 32]),
        "winter_tree" => (XMAS, *[[32, 48, 32, 48], [0, 48, 32, 48], [0, 96, 32, 48]].get(i)?),
        "armor_stand" => (SMITH, [48 + 16 * n, 64, 16, 32]),
        "armchair" => (SOFAS, [128 + 32 * n, 104, 32, 24]),
        "sofa" => (SOFAS, [32 * n, 8, 32, 24]),
        "cat_tower" => (CATS, [32, 32 * n, 32, 32]),
        "door_wood" => (DOORS, [16 * [1, 0, 2, 3, 4, 5, 6, 7].get(i)? + 1, 3, 15, 23]),
        "window_wood" | "window_stone" if n < 11 => (OPENINGS, window(i)?),
        "window_wood" | "window_stone" => (OPENINGS, [32 * *[1, 0, 2, 3, 4, 5, 6, 7, 8].get(i - 11)? + 1, 152, 30, 18]),
        "rug_small" => (PART_11, *[[276, 19, 24, 10], [276, 35, 24, 10], [276, 51, 24, 10], [276, 67, 24, 10], [120, 11, 18, 19], [82, 5, 25, 25], [257, 65, 15, 14], [256, 82, 15, 13]].get(i)?),
        _ => return None,
    };
    Some((path, rect))
}

fn window(i: usize) -> Option<Rect> {
    [[48, 112, 16, 16], [64, 112, 16, 16], [112, 112, 16, 16], [112, 126, 16, 18], [0, 128, 16, 16], [48, 128, 16, 16], [96, 128, 16, 16], [256, 124, 16, 20], [176, 128, 16, 16], [224, 128, 16, 16], [240, 128, 16, 16]].get(i).copied()
}

pub fn cuts(id: &str, look: u8) -> Vec<Cut> {
    let Some((path, rect)) = spot(id, look) else { return Vec::new() };
    let mut out = vec![Cut { path, rect, at: None }];
    if id == "dog_house" && look > 1 {
        out[0].rect = [7, 2, 34, 42];
        out.push(Cut { path: DOG_HOUSE, rect: [10 + 48 * (i32::from(look) - 1), 70, 28, 22], at: Some((4, 20)) });
    }
    out
}

const PLAIN: [(Rgb, Rgb); 13] = [
    ([217, 168, 138], [171, 102, 89]),
    ([171, 102, 89], [96, 44, 53]),
    ([87, 102, 138], [52, 61, 97]),
    ([244, 244, 250], [210, 224, 238]),
    ([255, 170, 176], [204, 94, 134]),
    ([255, 176, 221], [184, 62, 171]),
    ([236, 173, 119], [217, 136, 76]),
    ([247, 219, 198], [171, 102, 89]),
    ([0, 194, 165], [2, 70, 89]),
    ([46, 175, 199], [40, 110, 208]),
    ([238, 106, 14], [198, 54, 27]),
    ([190, 98, 59], [129, 57, 41]),
    ([255, 199, 27], [255, 157, 14]),
];

pub fn paint(look: u8) -> (Rgb, Rgb) {
    PLAIN[usize::from(look) % PLAIN.len()]
}

pub fn floor_tile(id: &str, look: u8) -> Option<Rect> {
    let n = i32::from(look);
    let (x, y) = (n % 3, n / 3);
    let left = match id {
        "floor_plank" => 208,
        "floor_board" => 256,
        "floor_tile" => 464,
        "floor_brick" => 512,
        "floor_diamond" => return Some([368 + 16 * (n % 2), 16 * (n / 2), 16, 16]),
        _ => return None,
    };
    Some([left + 16 * x, 16 * y, 16, 16])
}

pub fn roof_dye(look: u8) -> Rgb {
    [[70, 88, 128], [140, 46, 62], [56, 54, 66], [222, 112, 50], [66, 132, 80], [222, 120, 160], [38, 156, 152]][usize::from(look) % 7]
}

pub enum Dye {
    Plain(Rgb),
    Check(Rgb),
}

pub fn rug_dye(id: &str, look: u8) -> Option<Dye> {
    Some(match (id, look) {
        ("rug_red", _) => Dye::Plain([186, 32, 54]),
        ("rug_blue", _) => Dye::Plain([40, 104, 200]),
        ("rug_soft", n) => match n {
            0 => Dye::Plain([122, 58, 156]),
            1 => Dye::Plain([52, 124, 74]),
            2 => Dye::Plain([222, 112, 44]),
            3 => Dye::Plain([226, 120, 160]),
            4 => Dye::Plain([232, 208, 172]),
            5 => Dye::Plain([58, 54, 68]),
            6 => Dye::Plain([30, 148, 150]),
            7 => Dye::Check([198, 44, 60]),
            8 => Dye::Check([52, 116, 204]),
            9 => Dye::Check([70, 146, 82]),
            _ => Dye::Check([228, 124, 166]),
        },
        _ => return None,
    })
}
