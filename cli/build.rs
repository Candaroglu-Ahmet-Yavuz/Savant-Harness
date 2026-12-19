//! Build-time catalog extraction: the single source of truth for model
//! names and ordering is `konsol-app/src-tauri/src/catalog.rs`.
//! This script reads that file (never writes to it) and generates
//! `catalog_data.rs` with the discipline/character tables, so the CLI
//! can never drift from the console app's catalog.
use std::{env, fs, path::PathBuf};

fn quoted_strings(segment: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = segment.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut j = i + 1;
            let mut raw: Vec<u8> = Vec::new();
            while j < bytes.len() && bytes[j] != b'"' {
                if bytes[j] == b'\\' && j + 1 < bytes.len() {
                    j += 1;
                }
                raw.push(bytes[j]);
                j += 1;
            }
            out.push(String::from_utf8(raw).expect("catalog strings must be UTF-8"));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let catalog_path = root.join("../konsol-app/src-tauri/src/catalog.rs");
    println!("cargo:rerun-if-changed={}", catalog_path.display());
    let src = fs::read_to_string(&catalog_path)
        .unwrap_or_else(|e| panic!("cannot read catalog source {}: {e}", catalog_path.display()));

    let disc_seg = src
        .split("const DISCIPLINES")
        .nth(1)
        .and_then(|s| s.split("const CHARACTERS").next())
        .expect("DISCIPLINES block not found in catalog.rs");
    let char_seg = src
        .split("const CHARACTERS")
        .nth(1)
        .and_then(|s| s.split("pub fn profiles").next())
        .expect("CHARACTERS block not found in catalog.rs");

    // Per discipline the source order is: code, name, budget, member x3, flagship_role.
    let d = quoted_strings(disc_seg);
    assert!(d.len() == 28, "expected 28 discipline strings, got {}", d.len());
    let c = quoted_strings(char_seg);
    assert!(c.len() == 6, "expected 6 character strings, got {}", c.len());

    let mut gen = String::from("// @generated from konsol-app/src-tauri/src/catalog.rs — do not edit.\n");
    gen.push_str("pub struct Discipline { pub code: &'static str, pub name: &'static str, pub budget: &'static str, pub members: [&'static str; 3], pub flagship_role: &'static str }\n");
    gen.push_str("pub static DISCIPLINES: [Discipline; 4] = [\n");
    for k in 0..4 {
        let b = &d[k * 7..k * 7 + 7];
        gen.push_str(&format!(
            "    Discipline {{ code: {:?}, name: {:?}, budget: {:?}, members: [{:?}, {:?}, {:?}], flagship_role: {:?} }},\n",
            b[0], b[1], b[2], b[3], b[4], b[5], b[6]
        ));
    }
    gen.push_str("];\n");
    gen.push_str("pub static CHARACTERS: [(&str, &str); 3] = [");
    for k in 0..3 {
        gen.push_str(&format!("({:?}, {:?}), ", c[k * 2], c[k * 2 + 1]));
    }
    gen.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("catalog_data.rs");
    fs::write(out, gen).unwrap();
}
