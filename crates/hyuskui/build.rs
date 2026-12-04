//! Embeds /registry into the binary so `cargo hyuskui` works offline.
//!
//! In the repo it reads ../../registry. A published crate can't reach outside its own folder,
//! so `publish.sh` copies the registry into ./registry first, and that copy wins when present.

use std::{env, fs, path::PathBuf};

#[derive(serde::Deserialize)]
struct Manifest {
    items: Vec<Item>,
}

#[derive(serde::Deserialize)]
struct Item {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    description: String,
    dependencies: Vec<String>,
    /// crates.io dependencies, in `cargo add` syntax such as `hyuskui-qrcode@=0.1.0`.
    #[serde(default)]
    crates: Vec<String>,
    files: Vec<String>,
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let bundled = manifest_dir.join("registry");
    let registry = if bundled.join("registry.json").exists() {
        bundled
    } else {
        manifest_dir.join("../../registry")
    };
    let registry = registry.canonicalize().expect("registry/ not found");
    let manifest_path = registry.join("registry.json");
    println!("cargo:rerun-if-changed={}", registry.display());

    let manifest: Manifest =
        serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).expect("bad registry.json");

    let mut out = String::from("pub static ITEMS: &[Item] = &[\n");
    for item in &manifest.items {
        out.push_str(&format!(
            "    Item {{ name: {:?}, kind: {:?}, description: {:?}, dependencies: &{:?}, crates: &{:?}, files: &[\n",
            item.name, item.kind, item.description, item.dependencies, item.crates
        ));
        for file in &item.files {
            let source = registry.join(file);
            println!("cargo:rerun-if-changed={}", source.display());
            out.push_str(&format!(
                "        File {{ target: {:?}, content: include_str!({:?}) }},\n",
                format!("src/{file}"),
                source.display().to_string()
            ));
        }
        out.push_str("    ] },\n");
    }
    out.push_str("];\n");

    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("registry.rs"), out).unwrap();
}
