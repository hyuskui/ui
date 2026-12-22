use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use similar::TextDiff;

use crate::registry::{self, Item};

/// The GPUI release and Rust version the registry is checked against. Bump together.
const TESTED_GPUI: &str = "0.3";
const TESTED_RUST: &str = "1.100.0";

const UI_MOD_HEADER: &str = "//! Components added with `cargo hyuskui add`. They are yours: edit freely.\n\n// Components expose more options than any one app uses.\n#![allow(dead_code)]\n\n";
const ANDROID_MOD_HEADER: &str = "//! Android components added with `cargo hyuskui add android/<name>`. They are yours: edit freely.\n\n// Components expose more options than any one app uses.\n#![allow(dead_code)]\n\n";
const IOS_MOD_HEADER: &str = "//! iOS components added with `cargo hyuskui add ios/<name>`. They are yours: edit freely.\n\n// Components expose more options than any one app uses.\n#![allow(dead_code)]\n\n";

pub struct Project {
    root: PathBuf,
}

impl Project {
    /// Finds the nearest directory with a Cargo.toml, starting at `path` or the current directory.
    pub fn locate(path: Option<PathBuf>) -> Result<Self> {
        let start = match path {
            Some(path) => path,
            None => std::env::current_dir()?,
        };
        let start = start
            .canonicalize()
            .with_context(|| format!("{} does not exist", start.display()))?;
        let mut dir: &Path = &start;
        loop {
            if dir.join("Cargo.toml").is_file() {
                return Ok(Self {
                    root: dir.to_path_buf(),
                });
            }
            match dir.parent() {
                Some(parent) => dir = parent,
                None => bail!("no Cargo.toml found in {} or any parent directory", start.display()),
            }
        }
    }

    /// Writes src/theme.rs and src/ui/mod.rs and declares both modules in the crate root.
    pub fn init(&self) -> Result<()> {
        let theme = registry::find("theme").expect("registry has a theme");
        for file in theme.files {
            self.write_new(file.target, file.content, false)?;
        }

        let ui_mod = self.root.join("src/ui/mod.rs");
        if !ui_mod.exists() {
            fs::create_dir_all(ui_mod.parent().unwrap())?;
            fs::write(&ui_mod, UI_MOD_HEADER)?;
            println!("created src/ui/mod.rs");
        }

        self.declare_root_modules(&["theme", "ui"])
    }

    /// Declares `mod name;` in the crate root for each module it doesn't declare yet.
    fn declare_root_modules(&self, modules: &[&str]) -> Result<()> {
        let crate_root = self.crate_root()?;
        let relative = crate_root
            .strip_prefix(&self.root)
            .unwrap_or(&crate_root)
            .display()
            .to_string();
        let mut source = fs::read_to_string(&crate_root)?;
        let mut changed = false;
        for module in modules {
            if !declares_module(&source, module) {
                source = insert_module(&source, module);
                changed = true;
                println!("declared `mod {module};` in {relative}");
            }
        }
        if changed {
            fs::write(&crate_root, source)?;
        }
        Ok(())
    }

    /// Adds a component, or shared code like `icons`, along with what it depends on.
    pub fn add(&self, item: &Item, overwrite: bool) -> Result<()> {
        for dependency in item.dependencies {
            // `init` already wrote the theme.
            if let Some(dep) = registry::find(dependency).filter(|dep| dep.name != "theme") {
                self.add(dep, overwrite)?;
            }
        }
        for file in item.files {
            self.write_new(file.target, file.content, overwrite)?;
        }
        if item.kind == "registry:ui" {
            return self.register_module("src/ui/mod.rs", UI_MOD_HEADER, item.name);
        }
        if item.kind == "registry:ios" {
            // `ios/list` lives at src/ios/list.rs, as `crate::ios::list`.
            let module = item.name.trim_start_matches("ios/");
            self.register_module("src/ios/mod.rs", IOS_MOD_HEADER, module)?;
            return self.declare_root_modules(&["ios"]);
        }
        if item.kind == "registry:android" {
            // `android/list` lives at src/android/list.rs, as `crate::android::list`.
            let module = item.name.trim_start_matches("android/");
            self.register_module("src/android/mod.rs", ANDROID_MOD_HEADER, module)?;
            return self.declare_root_modules(&["android"]);
        }
        // Shared code lives at the crate root, as src/<name>.rs.
        let modules: Vec<&str> = item
            .files
            .iter()
            .filter_map(|file| file.target.strip_prefix("src/")?.strip_suffix(".rs"))
            .filter(|module| !module.contains('/'))
            .collect();
        self.declare_root_modules(&modules)
    }

    pub fn diff(&self, item: &Item) -> Result<()> {
        let mut identical = true;
        for file in item.files {
            let path = self.root.join(file.target);
            let Ok(local) = fs::read_to_string(&path) else {
                println!(
                    "{} is not in this project. Add it with `cargo hyuskui add {}`.",
                    file.target, item.name
                );
                continue;
            };
            if local == file.content {
                continue;
            }
            identical = false;
            let diff = TextDiff::from_lines(file.content, local.as_str());
            print!(
                "{}",
                diff.unified_diff()
                    .context_radius(3)
                    .header(&format!("registry/{}", file.target), &format!("local/{}", file.target))
            );
        }
        if identical {
            println!("{} matches the registry.", item.name);
        }
        Ok(())
    }

    /// Runs `cargo add` for the crates.io dependencies of `items` and everything they depend on,
    /// skipping crates the manifest already lists so a pinned version is never changed.
    pub fn add_crates(&self, items: &[&Item]) -> Result<()> {
        let manifest_path = self.root.join("Cargo.toml");
        let manifest = fs::read_to_string(&manifest_path).unwrap_or_default();
        let mut specs = Vec::new();
        for item in items {
            collect_crates(item, &mut specs);
        }
        specs.retain(|spec| !declares_dependency(&manifest, crate_name(spec)));
        if specs.is_empty() {
            return Ok(());
        }

        // A `wasm:` prefix marks a crate only the web build needs, added under that target so
        // desktop builds don't compile it.
        let (wasm, all): (Vec<&str>, Vec<&str>) = specs.iter().partition(|spec| spec.starts_with(WASM_PREFIX));
        let wasm: Vec<&str> = wasm.iter().map(|spec| &spec[WASM_PREFIX.len()..]).collect();
        for (specs, target) in [(all, None), (wasm, Some(WASM_TARGET))] {
            if specs.is_empty() {
                continue;
            }
            // Cargo sets $CARGO for subcommands, so this is the same toolchain that ran us.
            let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
            let mut command = std::process::Command::new(cargo);
            command.arg("add").arg("--manifest-path").arg(&manifest_path);
            if let Some(target) = target {
                command.arg("--target").arg(target);
            }
            let status = command.args(&specs).status().context("running `cargo add`")?;
            if !status.success() {
                let target = target.map(|t| format!(" --target '{t}'")).unwrap_or_default();
                bail!(
                    "`cargo add{target} {}` failed; run it yourself to finish the install",
                    specs.join(" ")
                );
            }
        }
        Ok(())
    }

    pub fn check_gpui(&self) {
        let manifest = fs::read_to_string(self.root.join("Cargo.toml")).unwrap_or_default();
        if !declares_dependency(&manifest, "gpui") {
            println!(
                "\nnote: this crate does not depend on gpui yet. The components are tested against GPUI \
                 {TESTED_GPUI} and Rust {TESTED_RUST}. Add it under [dependencies]:\n\n  \
                 gpui = \"{TESTED_GPUI}\"\n  \
                 gpui_platform = {{ version = \"{TESTED_GPUI}\", features = [\"font-kit\", \"wayland\", \"x11\"] }}"
            );
        }
    }

    fn crate_root(&self) -> Result<PathBuf> {
        for candidate in ["src/lib.rs", "src/main.rs"] {
            let path = self.root.join(candidate);
            if path.is_file() {
                return Ok(path);
            }
        }
        bail!("found neither src/lib.rs nor src/main.rs in {}", self.root.display())
    }

    /// The files of `item` and what it depends on that you have edited: they exist and differ
    /// from the registry, so `add --overwrite` would replace your changes.
    pub fn edited_files(&self, item: &Item) -> Vec<&'static str> {
        let mut edited = Vec::new();
        self.collect_edited(item, &mut edited);
        edited
    }

    fn collect_edited(&self, item: &Item, edited: &mut Vec<&'static str>) {
        for dependency in item.dependencies {
            // `add` skips the theme too: `init` owns it.
            if let Some(dep) = registry::find(dependency).filter(|dep| dep.name != "theme") {
                self.collect_edited(dep, edited);
            }
        }
        for file in item.files {
            let path = self.root.join(file.target);
            let differs = path.exists() && fs::read_to_string(&path).map_or(true, |existing| existing != file.content);
            if differs && !edited.contains(&file.target) {
                edited.push(file.target);
            }
        }
    }

    fn write_new(&self, target: &str, content: &str, overwrite: bool) -> Result<()> {
        let path = self.root.join(target);
        if path.exists() && !overwrite {
            if fs::read_to_string(&path).is_ok_and(|existing| existing == content) {
                return Ok(());
            }
            println!(
                "kept your copy of {target}: it differs from the registry (`cargo hyuskui diff` shows how; --overwrite replaces it)"
            );
            return Ok(());
        }
        let existed = path.exists();
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, content).with_context(|| format!("writing {}", path.display()))?;
        println!("{} {target}", if existed { "replaced" } else { "added" });
        Ok(())
    }

    /// Declares `pub mod name;` in a module file such as src/ui/mod.rs, creating it with `header`.
    fn register_module(&self, mod_file: &str, header: &str, name: &str) -> Result<()> {
        let path = self.root.join(mod_file);
        let source = fs::read_to_string(&path).unwrap_or_else(|_| header.to_string());
        if declares_module(&source, name) {
            return Ok(());
        }
        let line = format!("pub mod {name};");

        // Keep a file of only comments and `pub mod` lines sorted; otherwise just append.
        let only_mods = source.lines().all(|l| {
            let l = l.trim();
            l.is_empty()
                || l.starts_with("//")
                || l.starts_with("#![")
                || (l.starts_with("pub mod ") && l.ends_with(';'))
        });
        let updated = if only_mods {
            let header: String = source
                .lines()
                .take_while(|l| !l.trim_start().starts_with("pub mod "))
                .map(|l| format!("{l}\n"))
                .collect();
            let mut mods: Vec<String> = source
                .lines()
                .filter(|l| l.trim_start().starts_with("pub mod "))
                .map(|l| l.trim().to_string())
                .chain([line])
                .collect();
            mods.sort();
            format!("{header}{}\n", mods.join("\n"))
        } else {
            format!("{}{}{line}\n", source, if source.ends_with('\n') { "" } else { "\n" })
        };
        fs::write(&path, updated)?;
        Ok(())
    }
}

fn collect_crates(item: &Item, out: &mut Vec<&'static str>) {
    for dependency in item.dependencies {
        if let Some(dep) = registry::find(dependency) {
            collect_crates(dep, out);
        }
    }
    for spec in item.crates {
        match out.iter().position(|seen| crate_name(seen) == crate_name(spec)) {
            None => out.push(spec),
            // A crate any item needs on every target wins over a web-only request for it.
            Some(ix) if out[ix].starts_with(WASM_PREFIX) && !spec.starts_with(WASM_PREFIX) => out[ix] = spec,
            Some(_) => {}
        }
    }
}

/// Marks a registry crate spec as needed only on the web, e.g. `wasm:js-sys@0.3`.
const WASM_PREFIX: &str = "wasm:";
/// Browser wasm only: WASI targets have no JavaScript host for crates like js-sys.
const WASM_TARGET: &str = "cfg(all(target_arch = \"wasm32\", target_os = \"unknown\"))";

/// `hyuskui-qrcode@=0.1.0` -> `hyuskui-qrcode`, and `wasm:js-sys@0.3` -> `js-sys`.
fn crate_name(spec: &str) -> &str {
    let spec = spec.strip_prefix(WASM_PREFIX).unwrap_or(spec);
    spec.split('@').next().unwrap_or(spec)
}

/// Whether a manifest line declares `name`, as `name = ...`, `name.workspace = true` or a
/// `[dependencies.name]` table. A line-level check, so it also counts dev and target deps.
fn declares_dependency(manifest: &str, name: &str) -> bool {
    manifest.lines().any(|line| {
        let line = line.trim();
        let key = line
            .strip_prefix('[')
            .and_then(|table| table.strip_suffix(']'))
            .and_then(|table| table.rsplit_once('.'))
            .map(|(section, key)| (section.ends_with("dependencies"), key));
        match key {
            Some((true, key)) => key.trim() == name,
            Some((false, _)) => false,
            None => line
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with([' ', '=', '.', '\t'])),
        }
    })
}

fn declares_module(source: &str, name: &str) -> bool {
    source.lines().any(|line| {
        let line = line.trim();
        let line = line.strip_prefix("pub ").unwrap_or(line);
        let line = line.strip_prefix("pub(crate) ").unwrap_or(line);
        line == format!("mod {name};") || line.starts_with(&format!("mod {name} "))
    })
}

/// Inserts `mod name;` after any leading inner attributes and `//!` doc comments.
fn insert_module(source: &str, name: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at].trim_start();
        if line.starts_with("#![") || line.starts_with("//!") {
            at += 1;
        } else {
            break;
        }
    }
    // Put it after other `mod` lines that directly follow the header, to keep them together.
    while at < lines.len() && lines[at].trim_start().starts_with("mod ") {
        at += 1;
    }
    let mut out: Vec<String> = lines[..at].iter().map(|l| l.to_string()).collect();
    if at > 0 && !lines[at - 1].trim_start().starts_with("mod ") && !lines[at - 1].trim().is_empty() {
        out.push(String::new());
    }
    out.push(format!("mod {name};"));
    if at < lines.len() && !lines[at].trim().is_empty() && !lines[at].trim_start().starts_with("mod ") {
        out.push(String::new());
    }
    out.extend(lines[at..].iter().map(|l| l.to_string()));
    let mut result = out.join("\n");
    if source.ends_with('\n') {
        result.push('\n');
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_after_inner_attributes() {
        let source = "#![cfg_attr(target_family = \"wasm\", no_main)]\n\nuse gpui::App;\n";
        let out = insert_module(source, "theme");
        assert_eq!(
            out,
            "#![cfg_attr(target_family = \"wasm\", no_main)]\n\nmod theme;\n\nuse gpui::App;\n"
        );
    }

    #[test]
    fn groups_with_existing_mods() {
        let out = insert_module("mod app;\n\nfn main() {}\n", "theme");
        assert_eq!(out, "mod app;\nmod theme;\n\nfn main() {}\n");
    }

    #[test]
    fn detects_declared_dependencies() {
        let manifest = "[package]\nname = \"app\"\n\n[dependencies]\nsha3 = \"0.10\"\ngpui.workspace = true\n\n[dependencies.serde]\nversion = \"1\"\n";
        assert!(declares_dependency(manifest, "sha3"));
        assert!(declares_dependency(manifest, "gpui"));
        assert!(declares_dependency(manifest, "serde"));
        assert!(!declares_dependency(manifest, "sha"));
        assert!(!declares_dependency(manifest, "app"));
        assert!(!declares_dependency(manifest, "package"));
    }

    #[test]
    fn collects_crates_from_dependencies() {
        let qr_code = registry::find("qr_code").expect("registry has qr_code");
        let mut specs = Vec::new();
        collect_crates(qr_code, &mut specs);
        collect_crates(qr_code, &mut specs);
        assert_eq!(specs, ["hyuskui-qrcode@=0.1.0"]);
        assert_eq!(crate_name("hyuskui-qrcode@=0.1.0"), "hyuskui-qrcode");
    }

    #[test]
    fn finds_only_edited_files() {
        let dir = std::env::temp_dir().join(format!("hyuskui-edited-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let project = Project { root: dir.clone() };
        let label = registry::find("label").expect("registry has label");
        let file = &label.files[0];
        assert!(project.edited_files(label).is_empty(), "a missing file is not an edit");

        let path = dir.join(file.target);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, file.content).unwrap();
        assert!(
            project.edited_files(label).is_empty(),
            "the registry's own copy is not an edit"
        );

        fs::write(&path, format!("{}\n// mine\n", file.content)).unwrap();
        assert_eq!(project.edited_files(label), [file.target]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn detects_declared_modules() {
        assert!(declares_module("pub mod ui;\n", "ui"));
        assert!(declares_module("mod theme;\n", "theme"));
        assert!(!declares_module("mod theme_extra;\n", "theme"));
    }
}
