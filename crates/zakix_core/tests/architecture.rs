//! Le regole di struttura che il compilatore non controlla (docs/architettura.md, punto 5).

use std::fs;
use std::path::Path;

#[test]
fn given_the_core_when_reading_its_manifest_then_it_depends_on_nothing() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = fs::read_to_string(manifest).expect("il Cargo.toml del core");

    assert!(!text.contains("dependencies"), "il core non ha dipendenze (ADR 0002)");
}

#[test]
fn given_the_core_when_reading_its_root_then_it_has_no_std_and_no_floats() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs");
    let text = fs::read_to_string(root).expect("il lib.rs del core");

    assert!(text.contains("#![no_std]") && text.contains("#![deny(clippy::float_arithmetic)]"));
    assert!(!text.contains("extern crate alloc"), "il core non alloca (ADR 0002)");
}
