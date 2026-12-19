use image::RgbImage;
use serde_json::Value;

const W: u32 = 8192;
const H: u32 = 4096;

const WATER: u8 = 0;
const POLAR_ICE: u8 = 1;
const TUNDRA: u8 = 2;
const TAIGA: u8 = 3;
const FOREST: u8 = 4;
const RAINFOREST: u8 = 5;
const GRASSLAND: u8 = 6;
const DESERT: u8 = 7;
const MOUNTAIN: u8 = 8;
const GRASS: u8 = 9;
const CITY: u8 = 10;
const LAKE: u8 = 11;

const CLASS_NAMES: [&str; 12] = [
    "water", "polar ice", "tundra", "taiga", "forest", "rainforest", "grassland", "desert",
    "mountain", "grass", "city", "lake",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: earthgen <bluemarble.jpg> <natural-earth-dir> [out_dir]");
        std::process::exit(2);
    }
    let ne = |name: &str| format!("{}/{name}.geojson", args[2]);
    let out_dir = args.get(3).cloned().unwrap_or_else(|| "assets".to_string());

    println!("decoding Blue Marble…");
    let mut reader = image::ImageReader::open(&args[1]).expect("open blue marble");
    reader.no_limits();
    let bm = reader
        .with_guessed_format()
        .unwrap()
        .decode()
        .expect("decode blue marble")
        .to_rgb8();
    println!("source {}x{}", bm.width(), bm.height());
    if std::env::var("PROBE").is_ok() {
        probe(&bm);
    }

    println!("rasterizing Natural Earth vectors…");
    let land = rasterize(&ne("ne_10m_land"));
    let lakes = rasterize(&ne("ne_10m_lakes"));
    let glaciers = rasterize(&ne("ne_10m_glaciated_areas"));
    let shelves = rasterize(&ne("ne_10m_antarctic_ice_shelves_polys"));
    let urban = rasterize(&ne("ne_10m_urban_areas"));
    let ranges = rasterize_where(&ne("ne_10m_geography_regions_polys"), |p| {
        p["FEATURECLA"] == "Range/mtn" || p["NAME"] == "PLATEAU OF TIBET"
    });

    println!("classifying…");
    let mut raster = vec![WATER; (W * H) as usize];
    for y in 0..H {
        for x in 0..W {
            let i = (y * W + x) as usize;
            raster[i] = if shelves[i] || (glaciers[i] && land[i]) {
                POLAR_ICE
            } else if !land[i] {
                WATER
            } else if lakes[i] {
                LAKE
            } else {
                let [r, g, b] = box_color(&bm, x, y);
                let jitter = (smooth_noise(x as f32 / 48.0, y as f32 / 48.0) - 0.5) * 7.0;
                let c = classify_land(r, g, b, lat_of_row(y) + jitter * lat_of_row(y).signum());
                if ranges[i] && matches!(c, DESERT | GRASSLAND | GRASS | TUNDRA) {
                    MOUNTAIN
                } else {
                    c
                }
            };
        }
    }

    let vegetation = |c: u8| !matches!(c, WATER | LAKE | POLAR_ICE | CITY);
    let src = raster.clone();
    for y in 1..H - 1 {
        for x in 0..W {
            let i = (y * W + x) as usize;
            if !vegetation(src[i]) {
                continue;
            }
            let mut counts = [0u8; 12];
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = (x as i32 + dx).rem_euclid(W as i32) as u32;
                    let ny = (y as i32 + dy) as u32;
                    let c = src[(ny * W + nx) as usize];
                    if vegetation(c) {
                        counts[c as usize] += 1;
                    }
                }
            }
            let (best, n) = counts.iter().enumerate().max_by_key(|(_, n)| **n).unwrap();
            if *n >= 5 {
                raster[i] = best as u8;
            }
        }
    }

    let cities = parse_cities(&ne("ne_10m_populated_places_simple"));
    for i in 0..raster.len() {
        if urban[i] && vegetation(raster[i]) {
            raster[i] = CITY;
        }
    }
    for (_, pop, lon, lat) in &cities {
        if *pop < 300_000 {
            continue;
        }
        let x = (((lon + 180.0) / 360.0 * W as f64) as u32).min(W - 1);
        let y = (((90.0 - lat) / 180.0 * H as f64) as u32).min(H - 1);
        let i = (y * W + x) as usize;
        if vegetation(raster[i]) {
            raster[i] = CITY;
        }
    }

    if let Ok(path) = std::env::var("PREVIEW") {
        write_preview(&raster, &path);
    }
    let rle = encode_rle(&raster);
    std::fs::create_dir_all(&out_dir).unwrap();
    std::fs::write(format!("{out_dir}/earth_biomes.rle"), &rle).unwrap();
    std::fs::write(
        format!("{out_dir}/earth_cities.json"),
        serde_json::to_string(&cities.iter().map(city_json).collect::<Vec<_>>()).unwrap(),
    )
    .unwrap();

    let mut counts = [0usize; 12];
    for &c in &raster {
        counts[c as usize] += 1;
    }
    println!("class counts:");
    for (name, n) in CLASS_NAMES.iter().zip(counts) {
        println!("  {name:>12}: {n}");
    }
    println!("samples:");
    for s in SAMPLES {
        let x = (((s.lon + 180.0) / 360.0 * W as f64) as u32).min(W - 1);
        let y = (((90.0 - s.lat) / 180.0 * H as f64) as u32).min(H - 1);
        let got = CLASS_NAMES[raster[(y * W + x) as usize] as usize];
        let ok = if got.starts_with(s.expect) { "ok " } else { "!! " };
        println!("  {ok}{:>22} expect {:>10} got {got}", s.name, s.expect);
    }
    println!("rle: {} bytes, {} cities", rle.len(), cities.len());
}

fn lat_of_row(y: u32) -> f32 {
    90.0 - (y as f32 + 0.5) / H as f32 * 180.0
}

fn box_color(bm: &RgbImage, x: u32, y: u32) -> [u8; 3] {
    let (sw, sh) = bm.dimensions();
    let x0 = (x as u64 * sw as u64 / W as u64) as u32;
    let x1 = (((x + 1) as u64 * sw as u64 / W as u64) as u32).max(x0 + 1).min(sw);
    let y0 = (y as u64 * sh as u64 / H as u64) as u32;
    let y1 = (((y + 1) as u64 * sh as u64 / H as u64) as u32).max(y0 + 1).min(sh);
    let mut acc = [0u32; 3];
    let mut n = 0u32;
    for sy in y0..y1 {
        for sx in x0..x1 {
            let p = bm.get_pixel(sx, sy).0;
            for k in 0..3 {
                acc[k] += p[k] as u32;
            }
            n += 1;
        }
    }
    acc.map(|v| (v / n.max(1)) as u8)
}

fn classify_land(r: u8, g: u8, b: u8, lat: f32) -> u8 {
    let (rf, gf, bf) = (r as f32, g as f32, b as f32);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let brightness = (rf + gf + bf) / 3.0;
    let sat = if max > 0.0 { (max - min) / max } else { 0.0 };
    let alat = lat.abs();

    if brightness > 200.0 && sat < 0.12 {
        return if alat > 50.0 { POLAR_ICE } else { MOUNTAIN };
    }
    let green = gf >= rf * 0.95 && gf >= bf;
    if green && brightness < 60.0 || brightness < 40.0 {
        return if alat < 23.5 {
            RAINFOREST
        } else if alat >= 55.0 || (alat >= 47.0 && brightness < 37.0) {
            TAIGA
        } else {
            FOREST
        };
    }
    if alat > 64.0 {
        return TUNDRA;
    }
    if rf > gf * 1.12 && brightness > 85.0 || rf > gf && brightness > 170.0 {
        return DESERT;
    }
    if alat >= 58.0 {
        return TUNDRA;
    }
    if green && gf > rf * 1.15 && sat > 0.6 {
        GRASS
    } else {
        GRASSLAND
    }
}

fn probe(bm: &RgbImage) {
    for s in SAMPLES {
        let x = (((s.lon + 180.0) / 360.0 * W as f64) as u32).min(W - 1);
        let y = (((90.0 - s.lat) / 180.0 * H as f64) as u32).min(H - 1);
        let [r, g, b] = box_color(bm, x, y);
        println!(
            "probe {:>22} expect {:>10} rgb=({r:>3},{g:>3},{b:>3}) -> {}",
            s.name,
            s.expect,
            CLASS_NAMES[classify_land(r, g, b, s.lat as f32) as usize]
        );
    }
}

fn rasterize(path: &str) -> Vec<bool> {
    rasterize_where(path, |_| true)
}

fn rasterize_where(path: &str, keep: impl Fn(&Value) -> bool) -> Vec<bool> {
    let data: Value = serde_json::from_str(
        &std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}")),
    )
    .unwrap();
    let mut mask = vec![false; (W * H) as usize];
    for f in data["features"].as_array().expect("features") {
        if !keep(&f["properties"]) {
            continue;
        }
        let geom = &f["geometry"];
        let polys: Vec<&Value> = match geom["type"].as_str() {
            Some("Polygon") => vec![&geom["coordinates"]],
            Some("MultiPolygon") => geom["coordinates"].as_array().unwrap().iter().collect(),
            _ => continue,
        };
        for poly in polys {
            fill_polygon(&mut mask, poly);
        }
    }
    mask
}

fn fill_polygon(mask: &mut [bool], poly: &Value) {
    let mut crossings: std::collections::BTreeMap<u32, Vec<f64>> = Default::default();
    for ring in poly.as_array().unwrap() {
        let pts: Vec<(f64, f64)> = ring
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                let lon = p[0].as_f64().unwrap();
                let lat = p[1].as_f64().unwrap();
                ((lon + 180.0) / 360.0 * W as f64, (90.0 - lat) / 180.0 * H as f64)
            })
            .collect();
        for k in 0..pts.len() {
            let (x0, y0) = pts[k];
            let (x1, y1) = pts[(k + 1) % pts.len()];
            if y0 == y1 {
                continue;
            }
            let (ylo, yhi) = if y0 < y1 { (y0, y1) } else { (y1, y0) };
            let r0 = (ylo - 0.5).ceil().max(0.0) as i64;
            let r1 = ((yhi - 0.5).ceil() as i64).min(H as i64);
            for row in r0..r1 {
                let yc = row as f64 + 0.5;
                let t = (yc - y0) / (y1 - y0);
                crossings.entry(row as u32).or_default().push(x0 + t * (x1 - x0));
            }
        }
    }
    for (row, mut xs) in crossings {
        xs.sort_by(f64::total_cmp);
        for pair in xs.chunks_exact(2) {
            let a = (pair[0] - 0.5).ceil().max(0.0) as u32;
            let b = ((pair[1] - 0.5).ceil().max(0.0) as u32).min(W);
            for x in a..b {
                mask[(row * W + x) as usize] = true;
            }
        }
    }
}

fn encode_rle(raster: &[u8]) -> Vec<u8> {
    let mut offsets = Vec::with_capacity(H as usize + 1);
    let mut runs: Vec<u8> = Vec::new();
    let mut run_count: u32 = 0;
    for y in 0..H {
        offsets.push(run_count);
        let row = &raster[(y * W) as usize..((y + 1) * W) as usize];
        let mut prev = u8::MAX;
        for (x, &c) in row.iter().enumerate() {
            if c != prev {
                runs.extend_from_slice(&(x as u16).to_le_bytes());
                runs.push(c);
                run_count += 1;
                prev = c;
            }
        }
    }
    offsets.push(run_count);
    let mut out = Vec::new();
    out.extend_from_slice(b"EBR1");
    out.extend_from_slice(&W.to_le_bytes());
    out.extend_from_slice(&H.to_le_bytes());
    for o in offsets {
        out.extend_from_slice(&o.to_le_bytes());
    }
    out.extend_from_slice(&runs);
    out
}

#[derive(Clone, Copy)]
struct SamplePoint {
    name: &'static str,
    lon: f64,
    lat: f64,
    expect: &'static str,
}

const SAMPLES: [SamplePoint; 20] = [
    SamplePoint { name: "Sahara", lon: 13.0, lat: 23.0, expect: "desert" },
    SamplePoint { name: "Amazon", lon: -62.0, lat: -3.0, expect: "rainforest" },
    SamplePoint { name: "Siberia", lon: 100.0, lat: 62.0, expect: "taiga" },
    SamplePoint { name: "Pacific", lon: -140.0, lat: 0.0, expect: "water" },
    SamplePoint { name: "Antarctica", lon: 20.0, lat: -75.0, expect: "polar" },
    SamplePoint { name: "Greenland", lon: -42.0, lat: 72.0, expect: "polar" },
    SamplePoint { name: "Tibet", lon: 88.0, lat: 33.0, expect: "mountain" },
    SamplePoint { name: "US prairie", lon: -102.0, lat: 41.0, expect: "grassland" },
    SamplePoint { name: "Sahel", lon: 15.0, lat: 13.0, expect: "grassland" },
    SamplePoint { name: "Germany", lon: 10.0, lat: 51.0, expect: "forest" },
    SamplePoint { name: "Outback", lon: 133.0, lat: -25.0, expect: "desert" },
    SamplePoint { name: "Kalahari", lon: 22.0, lat: -23.0, expect: "desert" },
    SamplePoint { name: "Borneo", lon: 114.0, lat: 1.0, expect: "rainforest" },
    SamplePoint { name: "N-China plain", lon: 115.0, lat: 35.0, expect: "grass" },
    SamplePoint { name: "Canada boreal", lon: -95.0, lat: 52.0, expect: "taiga" },
    SamplePoint { name: "Paris", lon: 2.35, lat: 48.85, expect: "city" },
    SamplePoint { name: "Mexico City", lon: -99.13, lat: 19.43, expect: "city" },
    SamplePoint { name: "Cairo", lon: 31.24, lat: 30.04, expect: "city" },
    SamplePoint { name: "Lake Superior", lon: -87.5, lat: 47.7, expect: "lake" },
    SamplePoint { name: "Wisconsin woods", lon: -90.0, lat: 45.5, expect: "forest" },
];

fn parse_cities(path: &str) -> Vec<(String, u32, f64, f64)> {
    let data: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("read geojson")).unwrap();
    let mut out = Vec::new();
    for f in data["features"].as_array().expect("features") {
        let props = &f["properties"];
        let name = props["name"]
            .as_str()
            .or(props["nameascii"].as_str())
            .unwrap_or("?")
            .to_string();
        let pop = props["pop_max"].as_u64().unwrap_or(0) as u32;
        let coords = f["geometry"]["coordinates"].as_array().expect("coords");
        let lon = coords[0].as_f64().unwrap_or(0.0);
        let lat = coords[1].as_f64().unwrap_or(0.0);
        if !name.is_empty() && name != "?" {
            out.push((name, pop, lon, lat));
        }
    }
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

fn city_json(c: &(String, u32, f64, f64)) -> Value {
    serde_json::json!({"n": c.0, "p": c.1, "lon": c.2, "lat": c.3})
}

fn write_preview(raster: &[u8], path: &str) {
    const COLORS: [[u8; 3]; 12] = [
        [30, 70, 140], [240, 245, 250], [170, 170, 140], [40, 90, 70], [50, 130, 50],
        [20, 90, 30], [190, 180, 100], [230, 200, 130], [120, 110, 100], [110, 180, 70],
        [200, 60, 60], [60, 120, 200],
    ];
    let (pw, ph) = (W / 4, H / 4);
    let img = image::RgbImage::from_fn(pw, ph, |x, y| {
        image::Rgb(COLORS[raster[((y * 4) * W + x * 4) as usize] as usize])
    });
    img.save(path).unwrap();
}

fn lattice_hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    (h & 0xffff) as f32 / 65535.0
}

fn smooth_noise(x: f32, y: f32) -> f32 {
    fn octave(x: f32, y: f32) -> f32 {
        let (xi, yi) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let a = lattice_hash(xi, yi) + (lattice_hash(xi + 1, yi) - lattice_hash(xi, yi)) * sx;
        let b = lattice_hash(xi, yi + 1)
            + (lattice_hash(xi + 1, yi + 1) - lattice_hash(xi, yi + 1)) * sx;
        a + (b - a) * sy
    }
    octave(x, y) * 0.65 + octave(x * 2.7 + 17.0, y * 2.7 - 9.0) * 0.35
}
