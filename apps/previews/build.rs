//! Mounts /registry as `crate::theme`, `crate::ui::*` and `crate::examples::*`, the same
//! module paths `cargo hyuskui add` produces, and builds a router from component name to demo.

use std::{env, fs, path::{Path, PathBuf}};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let registry = manifest_dir.join("../../registry").canonicalize().expect("registry/ not found");
    // A directory's mtime changes when files are added or removed, but cargo only checks
    // the paths it is told about, so name each directory and file.
    for dir in [registry.clone(), registry.join("ui"), registry.join("examples")] {
        println!("cargo:rerun-if-changed={}", dir.display());
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            println!("cargo:rerun-if-changed={}", entry.path().display());
        }
    }

    let mut out = String::new();
    out.push_str(&format!("#[path = {:?}]\npub mod theme;\n\n", registry.join("theme.rs").display().to_string()));

    out.push_str("pub mod ui {\n");
    for (stem, path) in rust_files(&registry.join("ui")) {
        out.push_str(&format!("    #[path = {:?}]\n    pub mod {stem};\n", path.display().to_string()));
    }
    out.push_str("}\n\n");

    let examples = rust_files(&registry.join("examples"));
    out.push_str("#[allow(dead_code)]\npub mod examples {\n");
    for (stem, path) in &examples {
        out.push_str(&format!("    #[path = {:?}]\n    pub mod {stem};\n", path.display().to_string()));
    }
    out.push_str("}\n\n");

    out.push_str("pub const DEMOS: &[&str] = &[");
    for (stem, _) in &examples {
        out.push_str(&format!("{:?}, ", stem.trim_end_matches("_demo")));
    }
    out.push_str("];\n\n");

    out.push_str("pub fn demo(name: &str, cx: &mut gpui::App) -> Option<gpui::AnyView> {\n    match name {\n");
    for (stem, path) in &examples {
        let source = fs::read_to_string(path).unwrap();
        let name = stem.trim_end_matches("_demo");
        let arm = if let Some(view) = render_struct(&source) {
            format!("Some(cx.new(|_| examples::{stem}::{view}::default()).into())")
        } else if let Some((func, takes_args)) = demo_fn(&source) {
            let call = if takes_args { format!("examples::{stem}::{func}(window, cx)") } else { format!("examples::{stem}::{func}()") };
            format!("Some(crate::stateless(cx, |window, cx| {{ let _ = (&window, &cx); gpui::IntoElement::into_any_element({call}) }}))")
        } else {
            panic!("{}: expected `impl Render for <View>` or `pub fn <name>(...) -> impl IntoElement`", path.display());
        };
        out.push_str(&format!("        {name:?} => {arm},\n"));
    }
    out.push_str("        _ => None,\n    }\n}\n");

    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("registry.rs"), out).unwrap();
}

fn rust_files(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "rs").then(|| (path.file_stem().unwrap().to_string_lossy().into_owned(), path))
        })
        .collect();
    files.sort();
    files
}

fn render_struct(source: &str) -> Option<String> {
    let rest = &source[source.find("impl Render for ")? + "impl Render for ".len()..];
    Some(rest.split(|c: char| !c.is_alphanumeric() && c != '_').next()?.to_string())
}

fn demo_fn(source: &str) -> Option<(String, bool)> {
    let rest = &source[source.find("pub fn ")? + "pub fn ".len()..];
    let name = rest.split('(').next()?.trim().to_string();
    let args = rest.split('(').nth(1)?.split(')').next()?.trim();
    Some((name, !args.is_empty()))
}
