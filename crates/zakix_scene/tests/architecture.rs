//! Le regole di struttura che il compilatore non controlla (docs/architettura.md, punto 5).

use std::fs;
use std::path::Path;

#[test]
fn given_the_scene_when_reading_its_manifest_then_it_depends_only_on_the_core() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = fs::read_to_string(manifest).expect("il Cargo.toml della scena");

    let (_, after) = text.split_once("[dependencies]").expect("le dipendenze");
    let (list, _) = after.split_once("\n\n").expect("un'altra sezione");
    assert_eq!(
        list.trim(),
        "zakix_core = { path = \"../zakix_core\" }",
        "la scena dipende solo dal core (ADR 0005)"
    );
}

#[test]
fn given_the_scene_when_reading_its_root_then_it_has_no_std_and_no_floats() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs");
    let text = fs::read_to_string(root).expect("il lib.rs della scena");

    assert!(text.contains("#![no_std]") && text.contains("#![deny(clippy::float_arithmetic)]"));
    assert!(!text.contains("extern crate alloc"), "la scena non alloca (ADR 0005)");
}

/// Ogni file della scena, senza le prove che ha in fondo.
fn sources(folder: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(folder).expect("la cartella dei sorgenti") {
        let path = entry.expect("una voce della cartella").path();
        if path.is_dir() {
            sources(&path, found);
        } else if !path.to_string_lossy().ends_with("tests.rs") {
            let text = fs::read_to_string(&path).expect("un sorgente");
            let code = text.split("#[cfg(test)]\nmod tests").next().unwrap_or_default();
            found.push((path.display().to_string(), code.to_owned()));
        }
    }
}

#[test]
fn given_the_scene_when_reading_its_code_then_no_number_is_wider_than_32_bits_or_floating() {
    let mut found = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut found);

    assert!(found.len() > 4, "i sorgenti non si trovano");
    for (path, code) in found {
        let words = code.lines().filter(|line| !line.trim_start().starts_with("//"));
        for word in words.flat_map(|line| line.split(|letter: char| !letter.is_alphanumeric())) {
            assert!(!["i64", "u64", "i128", "u128", "f16", "f32", "f64"].contains(&word), "{word} in {path}");
        }
    }
}
