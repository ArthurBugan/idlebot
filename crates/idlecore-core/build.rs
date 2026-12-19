use std::path::Path;

fn pack(name: &str) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(name);
    println!("cargo:rerun-if-changed={}", src.display());
    let raw = std::fs::read(&src).unwrap_or_else(|e| panic!("read {}: {e}", src.display()));
    let packed = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9);
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("{name}.z"));
    std::fs::write(out, packed).unwrap();
}

fn main() {
    pack("earth_biomes.rle");
    pack("earth_cities.json");
}
