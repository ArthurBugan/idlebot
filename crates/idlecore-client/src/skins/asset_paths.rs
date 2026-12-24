use super::*;

#[cfg(test)]
pub fn exists_exact_case(rel: &str) -> bool {
    let mut dir = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"));
    for part in rel.split('/') {
        let Ok(entries) = std::fs::read_dir(&dir) else { return false };
        if !entries.flatten().any(|e| e.file_name().to_str() == Some(part)) {
            return false;
        }
        dir.push(part);
    }
    !tracked_assets().is_some_and(|t| tracked_with_other_case(rel, t))
}

#[cfg(test)]
pub fn tracked_assets() -> Option<&'static std::collections::HashSet<String>> {
    static INDEX: std::sync::OnceLock<Option<std::collections::HashSet<String>>> = std::sync::OnceLock::new();
    INDEX
        .get_or_init(|| {
            let out = std::process::Command::new("git")
                .args(["ls-files", "-z", "--", "assets"])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .ok()?;
            if !out.status.success() {
                return None;
            }
            let set: std::collections::HashSet<String> = String::from_utf8(out.stdout)
                .ok()?
                .split('\0')
                .filter_map(|p| p.strip_prefix("assets/"))
                .map(str::to_string)
                .collect();
            (!set.is_empty()).then_some(set)
        })
        .as_ref()
}

#[cfg(test)]
pub fn tracked_with_other_case(rel: &str, tracked: &std::collections::HashSet<String>) -> bool {
    !tracked.contains(rel) && tracked.iter().any(|t| t.eq_ignore_ascii_case(rel))
}

#[cfg(test)]
pub fn web_safe_asset_path(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with('/')
        && !rel.split('/').any(|p| p.is_empty() || p == "." || p == "..")
        && !rel.chars().any(|c| c.is_whitespace() || matches!(c, '#' | '?' | '%' | '\\'))
}

#[cfg(test)]
mod sheet_path_tests {
    use super::*;

    #[test]
    fn every_character_sheet_exists_with_exact_case() {
        for name in CHARACTERS {
            for p in sheet_paths(name).into_iter().chain(action_paths(name)) {
                assert!(exists_exact_case(&p), "{p}");
                assert!(web_safe_asset_path(&p), "{p}");
            }
        }
    }

    #[test]
    fn every_character_has_a_swim_sheet_of_four_frames_by_three_rows() {
        for name in CHARACTERS {
            let p = &action_paths(name)[SWIM_SHEET];
            let png = std::fs::read(format!("{}/assets/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            assert_eq!((side(16), side(20)), (SWIM_FRAMES as u32 * FRAME_W, 3 * FRAME_H), "{p}");
        }
    }

    #[test]
    fn strokes_cycle_while_moving_and_treading_water_uses_two_frames() {
        let seen = |speed: f32| {
            let (mut t, mut f, mut all) = (0.0, 3, std::collections::BTreeSet::new());
            for _ in 0..200 {
                (t, f) = swim_step(t, f, 0.05, speed);
                all.insert(f);
            }
            all.len()
        };
        assert_eq!(seen(6.0), SWIM_FRAMES);
        assert_eq!(seen(0.0), 2);
    }

    #[test]
    fn every_character_uses_the_same_sword_sheet_name() {
        for name in CHARACTERS {
            assert!(sheet_paths(name)[3].ends_with("/Sword.png"), "{name}");
        }
    }
}

#[cfg(test)]
mod web_asset_path_tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn tracked_with_other_case_flags_only_case_variants() {
        let tracked: HashSet<String> = ["models/A/Sword.png".to_string()].into_iter().collect();
        assert!(tracked_with_other_case("models/A/sword.png", &tracked));
        assert!(tracked_with_other_case("models/a/Sword.png", &tracked));
        assert!(!tracked_with_other_case("models/A/Sword.png", &tracked));
        assert!(!tracked_with_other_case("models/A/Axe.png", &tracked));
    }

    #[test]
    fn web_safe_asset_path_rejects_url_hostile_paths() {
        assert!(web_safe_asset_path("models/Character/Character/Pre-made/Alex/Sword.png"));
        assert!(web_safe_asset_path("models/UI/speech_bubble,_emojis,_reaction.png"));
        assert!(!web_safe_asset_path("models/Some Dir/a.png"));
        assert!(!web_safe_asset_path("models/a#b.png"));
        assert!(!web_safe_asset_path("models/a?.png"));
        assert!(!web_safe_asset_path("models/a%20b.png"));
        assert!(!web_safe_asset_path("models/../a.png"));
        assert!(!web_safe_asset_path("/models/a.png"));
        assert!(!web_safe_asset_path("models//a.png"));
    }

    #[test]
    fn working_tree_asset_names_match_the_git_index_case() {
        let Some(tracked) = tracked_assets() else { return };
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"));
        let bad: Vec<&String> = tracked
            .iter()
            .filter(|p| root.join(p.as_str()).exists() && !exists_exact_case(p))
            .collect();
        assert!(bad.is_empty(), "on-disk case differs from git (breaks on case-sensitive web servers): {bad:#?}");
    }

    #[test]
    fn shipped_image_and_font_assets_are_web_safe() {
        let Some(tracked) = tracked_assets() else { return };
        let bad: Vec<&String> = tracked
            .iter()
            .filter(|p| p.starts_with("models/") || p.starts_with("fonts/"))
            .filter(|p| p.ends_with(".png") || p.ends_with(".ttf") || p.ends_with(".otf"))
            .filter(|p| !web_safe_asset_path(p))
            .collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    fn rust_sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                rust_sources(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }

    #[test]
    fn every_literal_asset_path_in_code_exists_with_exact_case() {
        let mut files = Vec::new();
        rust_sources(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")), &mut files);
        let mut bad = Vec::new();
        let mut seen = 0;
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            let src = text.split("#[cfg(test)]").next().unwrap_or_default();
            for root in ["\"models/", "\"fonts/", "\"audio/"] {
                for chunk in src.split(root).skip(1) {
                    let Some(end) = chunk.find('"') else { continue };
                    let lit = format!("{}{}", &root[1..], &chunk[..end]);
                    if lit.contains('{') || ![".png", ".ttf", ".otf", ".ogg", ".wav"].iter().any(|x| lit.ends_with(x)) {
                        continue;
                    }
                    seen += 1;
                    if !web_safe_asset_path(&lit) || !exists_exact_case(&lit) {
                        bad.push(format!("{}: {lit}", f.display()));
                    }
                }
            }
        }
        assert!(seen > 50, "{seen}");
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
