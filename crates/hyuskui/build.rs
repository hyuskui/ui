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
    template(&manifest_dir);
}

/// Embeds the app template `cargo hyuskui new` copies: ./template when bundled for publishing,
/// else ../../templates/app.
fn template(manifest_dir: &std::path::Path) {
    let bundled = manifest_dir.join("template");
    let dir = if bundled.join("Cargo.toml.tmpl").exists() {
        bundled
    } else {
        manifest_dir.join("../../templates/app")
    };
    let dir = dir.canonicalize().expect("templates/app not found");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files = Vec::new();
    walk(&dir, &dir, &mut files);
    files.sort();
    let mut out = String::from("pub static TEMPLATE: &[(&str, &[u8])] = &[\n");
    for rel in files {
        let full = dir.join(&rel);
        println!("cargo:rerun-if-changed={}", full.display());
        // The bundled copy names its manifest Cargo.toml.tmpl so cargo package keeps it.
        let target = rel.strip_suffix(".tmpl").unwrap_or(&rel);
        out.push_str(&format!(
            "    ({:?}, include_bytes!({:?})),\n",
            target,
            full.display().to_string()
        ));
    }
    out.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("template.rs"), out).unwrap();
}

fn walk(root: &std::path::Path, dir: &std::path::Path, files: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "target" || name == ".DS_Store" || name == "build" || name == ".gradle" || name == "jniLibs" {
            continue;
        }
        // Signing keys and credentials, the same list as the template's .gitignore: never embed one.
        // Android Studio writes local.properties by itself, so skip rather than fail the build.
        let secret = name.starts_with(".env")
            || name == "local.properties"
            || name == "google-services.json"
            || name == "GoogleService-Info.plist"
            || [".jks", ".keystore", ".p8", ".p12", ".mobileprovision", ".pem", ".key"]
                .iter()
                .any(|ext| name.ends_with(ext));
        if secret {
            println!(
                "cargo:warning=left {} out of the app template: it looks like a key or credential",
                path.display()
            );
            continue;
        }
        if path.is_dir() {
            // Tool state such as .omc or .idea isn't part of the template.
            if !name.starts_with('.') {
                walk(root, &path, files);
            }
        } else {
            files.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
}
