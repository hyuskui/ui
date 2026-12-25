//! `cargo hyuskui clean`: free the disk space old builds hold in the project's target directory.
//!
//! A GPUI app builds for several targets (the Mac, the iOS Simulator, iPhone, Android) in debug and
//! release, and each of those builds keeps gigabytes in `target/` long after you stop using it.
//! `cargo clean` throws all of them away, so the next run of every target starts from nothing.
//! This removes only the builds you haven't built in a while, plus the deploy dry runs, and keeps
//! the .ipa and .aab files `cargo hyuskui deploy` made.
//!
//! A build you still use grows too: every `cargo update`, GPUI bump or Rust upgrade compiles the
//! crates again next to the old copies, which cargo never deletes. Inside the builds it keeps, clean
//! also removes crates compiled from a version the project has since moved past, and everything an
//! older Rust toolchain compiled, once those haven't been built for the same number of days.

use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Options {
    pub days: u64,
    pub all: bool,
    /// Keep every build and remove only outdated versions and toolchains inside them, however
    /// recently they were built.
    pub outdated: bool,
    pub dry_run: bool,
    pub yes: bool,
}

/// One cargo build: a profile directory such as `debug` or `aarch64-apple-ios-sim/release`.
#[derive(Debug)]
struct Build {
    dir: PathBuf,
    /// When cargo last wrote a fingerprint here, which it does on every build of this target.
    last_built: Option<SystemTime>,
    bytes: u64,
}

/// What clean would remove, and why.
#[derive(Debug)]
struct Removal {
    /// What the listing shows, relative to the target directory.
    name: String,
    paths: Vec<PathBuf>,
    bytes: u64,
    reason: String,
}

impl Removal {
    fn whole(target: &Path, path: PathBuf, bytes: u64, reason: String) -> Self {
        Removal {
            name: relative(target, &path),
            paths: vec![path],
            bytes,
            reason,
        }
    }
}

/// One crate cargo compiled inside a build, in cargo's build-dir layout:
/// `<profile>/build/<crate>/<hash>/` holding `fingerprint/` and `out/`.
#[derive(Debug)]
struct Unit {
    dir: PathBuf,
    krate: String,
    /// Cargo's hash of the rustc that compiled it.
    rustc: Option<u64>,
    source: Option<Source>,
    last_built: Option<SystemTime>,
    bytes: u64,
}

/// Where a unit's code came from, when that's a crates.io version or a git revision.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Source {
    /// Versions that replace one another: a git repo, or a crate's semver-compatible range, so that
    /// syn 1 and syn 2 side by side are both kept.
    line: String,
    version: String,
}

pub fn run(path: Option<&Path>, options: &Options) -> Result<()> {
    let target = target_dir(path)?;
    if !target.is_dir() {
        println!("Nothing to clean: {} doesn't exist yet.", target.display());
        return Ok(());
    }
    if !is_cargo_target(&target) {
        bail!(
            "{} has no CACHEDIR.TAG from cargo, so clean won't delete anything in it",
            target.display()
        );
    }
    let builds = builds(&target);
    let total: u64 = builds.iter().map(|b| b.bytes).sum::<u64>() + size(&target.join("hyuskui"));
    let removals = plan(&target, &builds, options, SystemTime::now());

    match free_bytes(&target) {
        Some(free) => println!(
            "{}  {}  ({} free on this disk)",
            target.display(),
            megabytes(total),
            megabytes(free)
        ),
        None => println!("{}  {}", target.display(), megabytes(total)),
    }
    for build in &builds {
        let name = build
            .dir
            .strip_prefix(&target)
            .unwrap_or(&build.dir)
            .display()
            .to_string();
        let when = match build.last_built {
            Some(t) => ago(t),
            None => "never finished".into(),
        };
        println!("  {name:<36} {:>9}  built {when}", megabytes(build.bytes));
    }
    if removals.is_empty() {
        println!(
            "\nNothing here is outdated or unbuilt for {} day{}; nothing to remove. --days 0 or --all removes more.",
            options.days,
            if options.days == 1 { "" } else { "s" }
        );
        return Ok(());
    }

    let freed: u64 = removals.iter().map(|r| r.bytes).sum();
    let width = removals.iter().map(|r| r.name.len()).max().unwrap_or(0).max(36);
    println!("\nRemoves {}:", megabytes(freed));
    for r in &removals {
        println!("  {:<width$} {:>9}  {}", r.name, megabytes(r.bytes), r.reason);
    }
    if options.dry_run {
        println!("\nDry run: nothing removed.");
        return Ok(());
    }
    if !options.yes && !confirm("Remove them?")? {
        println!("Nothing removed.");
        return Ok(());
    }
    for path in removals.iter().flat_map(|r| &r.paths) {
        remove(path).with_context(|| format!("couldn't remove {}", path.display()))?;
    }
    println!(
        "Freed {}. The next build of a removed target starts from scratch.",
        megabytes(freed)
    );
    Ok(())
}

/// The target directory cargo uses for this project, honouring `CARGO_TARGET_DIR` and
/// `build.target-dir`.
fn target_dir(path: Option<&Path>) -> Result<PathBuf> {
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo.args(["metadata", "--no-deps", "--format-version", "1"]);
    if let Some(path) = path {
        cargo.current_dir(path);
    }
    let output = cargo.output().context("couldn't run cargo metadata")?;
    if !output.status.success() {
        bail!(
            "cargo metadata failed; run clean inside a Rust project, or pass --path\n{}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    target_directory(&output.stdout).context("cargo metadata didn't say where the target directory is")
}

/// The root object's `target_directory`. Only the root: package metadata, which any Cargo.toml can
/// fill, may hold a key of the same name.
fn target_directory(json: &[u8]) -> Option<PathBuf> {
    let value: serde_json::Value = serde_json::from_slice(json).ok()?;
    value.get("target_directory")?.as_str().map(PathBuf::from)
}

/// Cargo writes this tag into every target directory it creates; clean deletes nothing without it.
fn is_cargo_target(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("CACHEDIR.TAG"))
        .is_ok_and(|tag| tag.starts_with("Signature: 8a477f597d28d172789f06886806bc55"))
}

/// Every profile directory under the target directory: `target/<profile>` and
/// `target/<triple>/<profile>`. Cargo leaves a `.cargo-lock` in each, and older cargo a `.fingerprint`.
fn builds(target: &Path) -> Vec<Build> {
    let mut found = Vec::new();
    let mut look = |dir: &Path| {
        if dir.join(".cargo-lock").is_file() || dir.join(".fingerprint").is_dir() {
            let (bytes, last_built) = walk(dir);
            found.push(Build {
                dir: dir.to_path_buf(),
                last_built,
                bytes,
            });
            true
        } else {
            false
        }
    };
    for entry in children(target) {
        if entry.file_name().is_some_and(|n| n == "hyuskui") {
            continue;
        }
        if !look(&entry) {
            for inner in children(&entry) {
                look(&inner);
            }
        }
    }
    found.sort_by(|a, b| a.dir.cmp(&b.dir));
    found
}

fn plan(target: &Path, builds: &[Build], options: &Options, now: SystemTime) -> Vec<Removal> {
    let mut removals = Vec::new();
    let cutoff = now
        .checked_sub(DAY * options.days as u32)
        .unwrap_or(SystemTime::UNIX_EPOCH);
    for build in builds {
        let stale = build.last_built.is_none_or(|t| t <= cutoff) && !options.outdated;
        if options.all || stale {
            let reason = match (options.all, build.last_built) {
                (true, _) => "--all".to_string(),
                (false, Some(t)) => format!("last built {}", ago_from(t, now)),
                (false, None) => "never finished a build".to_string(),
            };
            removals.push(Removal::whole(target, build.dir.clone(), build.bytes, reason));
        } else {
            let cutoff = if options.outdated { now } else { cutoff };
            removals.extend(outdated(target, &units(&build.dir), cutoff, now));
        }
    }
    // Deploy's dry runs are never uploaded; the real bundles stay for --latest.
    let dry_runs = target.join("hyuskui/dry-run");
    if dry_runs.is_dir() {
        removals.push(Removal::whole(
            target,
            dry_runs.clone(),
            size(&dry_runs),
            "deploy dry runs".into(),
        ));
    }
    // Anything else cargo leaves at the top (doc/, package/, tmp/) only with --all.
    if options.all {
        for entry in children(target) {
            let is_build = builds.iter().any(|b| b.dir.starts_with(&entry));
            let name = entry
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !is_build && name != "hyuskui" && !name.starts_with('.') && name != "CACHEDIR.TAG" {
                removals.push(Removal::whole(target, entry.clone(), size(&entry), "--all".into()));
            }
        }
    }
    removals.retain(|r| r.bytes > 0 || r.paths.iter().any(|p| p.is_dir()));
    removals
}

/// Units in a build that nothing will use again: everything a Rust toolchain compiled that hasn't
/// built here since `cutoff` while another one has, and, per crate, versions or git revisions the
/// project moved past that haven't been built since `cutoff`. The newest of each always stays, so
/// at worst a project still on an old version rebuilds that one crate.
fn outdated(target: &Path, units: &[Unit], cutoff: SystemTime, now: SystemTime) -> Vec<Removal> {
    use std::collections::{BTreeMap, HashSet};
    let mut gone: HashSet<&Path> = HashSet::new();
    let mut removals = Vec::new();
    let newest = |group: &[&Unit]| group.iter().filter_map(|u| u.last_built).max();
    let profile = |unit: &Unit| {
        let build = unit.dir.parent().and_then(Path::parent).and_then(Path::parent);
        build.map(|b| relative(target, b)).unwrap_or_default()
    };

    let mut toolchains: BTreeMap<u64, Vec<&Unit>> = BTreeMap::new();
    for unit in units {
        if let Some(rustc) = unit.rustc {
            toolchains.entry(rustc).or_default().push(unit);
        }
    }
    let current = toolchains
        .iter()
        .max_by_key(|(_, group)| newest(group))
        .map(|(r, _)| *r);
    for (rustc, group) in &toolchains {
        let last = newest(group);
        if Some(*rustc) != current && last.is_none_or(|t| t <= cutoff) {
            gone.extend(group.iter().map(|u| u.dir.as_path()));
            removals.push(Removal {
                name: format!("{} ({} crates)", profile(group[0]), group.len()),
                paths: group.iter().map(|u| u.dir.clone()).collect(),
                bytes: group.iter().map(|u| u.bytes).sum(),
                reason: match last {
                    Some(t) => format!("older Rust toolchain, last built {}", ago_from(t, now)),
                    None => "older Rust toolchain".into(),
                },
            });
        }
    }

    let mut lines: BTreeMap<(&str, &str), BTreeMap<&str, Vec<&Unit>>> = BTreeMap::new();
    for unit in units.iter().filter(|u| !gone.contains(u.dir.as_path())) {
        if let Some(source) = &unit.source {
            lines
                .entry((&unit.krate, &source.line))
                .or_default()
                .entry(&source.version)
                .or_default()
                .push(unit);
        }
    }
    for ((krate, _), versions) in lines {
        if versions.len() < 2 {
            continue;
        }
        let Some((latest, _)) = versions.iter().max_by_key(|(_, group)| newest(group)) else {
            continue;
        };
        for (version, group) in &versions {
            if version == latest || newest(group).is_some_and(|t| t > cutoff) {
                continue;
            }
            let first = group[0];
            removals.push(Removal {
                name: format!("{}/build/{krate} {}", profile(first), short(version)),
                paths: group.iter().map(|u| u.dir.clone()).collect(),
                bytes: group.iter().map(|u| u.bytes).sum(),
                reason: format!("replaced by {}", short(latest)),
            });
        }
    }
    removals
}

/// Every unit under `<build>/build/<crate>/<hash>/`. Builds in cargo's older layout
/// (`deps/`, `.fingerprint/`) have none, so they're only ever removed whole.
fn units(build: &Path) -> Vec<Unit> {
    let mut found = Vec::new();
    for krate in children(&build.join("build")) {
        let name = krate
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        for dir in children(&krate) {
            let fingerprint = dir.join("fingerprint");
            if !fingerprint.is_dir() {
                continue;
            }
            let (bytes, last_built) = walk(&dir);
            found.push(Unit {
                rustc: rustc_hash(&fingerprint),
                source: dep_info_source(&dir.join("out")),
                krate: name.clone(),
                dir,
                last_built,
                bytes,
            });
        }
    }
    found
}

/// The `rustc` field of the unit's fingerprint JSON.
fn rustc_hash(fingerprint: &Path) -> Option<u64> {
    std::fs::read_dir(fingerprint)
        .ok()?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .find_map(|e| {
            let json: serde_json::Value = serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()?;
            json.get("rustc")?.as_u64()
        })
}

/// The source of the first file listed in the unit's `out/*.d` dep-info.
fn dep_info_source(out: &Path) -> Option<Source> {
    let d = std::fs::read_dir(out)
        .ok()?
        .flatten()
        .find(|e| e.path().extension().is_some_and(|x| x == "d"))?;
    let text = std::fs::read_to_string(d.path()).ok()?;
    let first = text.lines().next()?;
    // `<output>: <source> <source> ...`, spaces in paths escaped as `\ `. The output path is
    // absolute, so on Windows its drive letter has a colon too: split at the first ": ".
    let sources = &first[first.find(": ")? + 2..];
    let mut path = String::new();
    let mut chars = sources.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&' ') => path.push(chars.next()?),
            ' ' if path.is_empty() => {}
            ' ' => break,
            c => path.push(c),
        }
    }
    source_of(Path::new(&path))
}

/// `…/registry/src/<index>/<name>-<version>/…` or `…/git/checkouts/<repo>/<rev>/…`; anything else
/// (your own crates, path dependencies) has no version to be outdated by.
fn source_of(path: &Path) -> Option<Source> {
    let parts: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let after = |a: &str, b: &str| parts.windows(2).position(|w| w[0] == a && w[1] == b).map(|i| i + 2);
    if let Some(i) = after("registry", "src") {
        let package = parts.get(i + 1)?;
        let split = package
            .char_indices()
            .find(|&(i, c)| c == '-' && package[i + 1..].starts_with(|d: char| d.is_ascii_digit()))?
            .0;
        let (name, version) = (&package[..split], &package[split + 1..]);
        let mut numbers = version.split(['.', '-', '+']).map(|n| n.parse::<u64>().ok());
        let compatible = match (numbers.next().flatten(), numbers.next().flatten()) {
            (Some(0), Some(0)) => version.to_string(),
            (Some(0), Some(minor)) => format!("0.{minor}"),
            (Some(major), _) => major.to_string(),
            _ => version.to_string(),
        };
        return Some(Source {
            line: format!("{name} {compatible}"),
            version: version.to_string(),
        });
    }
    let i = after("git", "checkouts")?;
    Some(Source {
        line: parts.get(i)?.clone(),
        version: parts.get(i + 1)?.clone(),
    })
}

/// A version as the listing shows it: a git revision cut to seven characters.
fn short(version: &str) -> &str {
    if version.len() > 7 && version.chars().all(|c| c.is_ascii_hexdigit()) {
        &version[..7]
    } else {
        version
    }
}

fn relative(target: &Path, path: &Path) -> String {
    path.strip_prefix(target).unwrap_or(path).display().to_string()
}

/// Below this, `dev` and `deploy` suggest `cargo hyuskui clean` before they build.
const LOW_DISK: u64 = 10_000_000_000;

/// Bytes free on the disk holding `path`, from `df`. None where there's no `df` (Windows).
pub fn free_bytes(path: &Path) -> Option<u64> {
    let output = Command::new("df").arg("-Pk").arg(path).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let kilobytes: u64 = text.lines().nth(1)?.split_whitespace().nth(3)?.parse().ok()?;
    Some(kilobytes * 1024)
}

/// Says so when the disk is nearly full, since a GPUI build for one more target can take gigabytes.
pub fn warn_if_low(path: &Path) {
    if let Some(free) = free_bytes(path).filter(|&free| free < LOW_DISK) {
        eprintln!(
            "Only {} free on this disk. `cargo hyuskui clean` frees builds you haven't run in a while \
             and crates from outdated versions; `--dry-run` shows what first.",
            megabytes(free)
        );
    }
}

fn children(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    paths.sort();
    paths
}

/// Bytes under `path`, without following links.
fn size(path: &Path) -> u64 {
    walk(path).0
}

/// Bytes under `path` and the newest file's modification time, which is when cargo last wrote an
/// output there. Cargo's lock files are skipped: merely checking a build opens them.
fn walk(path: &Path) -> (u64, Option<SystemTime>) {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return (0, None);
    };
    if !meta.is_dir() {
        let lock = path.file_name().is_some_and(|n| n.to_string_lossy().ends_with("-lock"));
        return (meta.len(), if lock { None } else { meta.modified().ok() });
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return (0, None);
    };
    entries.flatten().fold((0, None), |(bytes, newest), e| {
        let (b, t) = walk(&e.path());
        (bytes + b, newest.max(t))
    })
}

fn remove(path: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn confirm(question: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() {
        bail!("no terminal to ask on; pass --yes to remove them, or --dry-run to only look");
    }
    print!("\n{question} [y/N] ");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}

fn megabytes(bytes: u64) -> String {
    let mb = bytes as f64 / 1_000_000.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0)
    } else {
        format!("{mb:.0} MB")
    }
}

fn ago(time: SystemTime) -> String {
    ago_from(time, SystemTime::now())
}

fn ago_from(time: SystemTime, now: SystemTime) -> String {
    let secs = now.duration_since(time).unwrap_or_default().as_secs();
    match secs / 86_400 {
        0 if secs < 3_600 => "just now".into(),
        0 => format!("{}h ago", secs / 3_600),
        1 => "yesterday".into(),
        d => format!("{d} days ago"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A profile directory in cargo's current layout (`build/<crate>/<hash>/`) whose outputs were
    /// last written `days_ago`, with a lock file touched just now.
    fn build_at(target: &Path, profile: &str, days_ago: u64, now: SystemTime) {
        let dir = target.join(profile);
        let out = dir.join("build/app/0a1b2c/out");
        fs::create_dir_all(&out).unwrap();
        let then = now - DAY * days_ago as u32;
        for (file, bytes) in [(out.join("libapp.rlib"), 1000), (dir.join("libapp.d"), 10)] {
            fs::write(&file, vec![0u8; bytes]).unwrap();
            File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(then)
                .unwrap();
        }
        fs::write(dir.join(".cargo-lock"), "").unwrap();
    }

    fn options(days: u64, all: bool) -> Options {
        Options {
            days,
            all,
            outdated: false,
            dry_run: true,
            yes: false,
        }
    }

    #[test]
    fn removes_only_builds_older_than_the_cutoff_and_keeps_shipped_bundles() {
        let now = SystemTime::now();
        let dir = Dir(std::env::temp_dir().join(format!("hyuskui-clean-{}", std::process::id())));
        let target = &dir.0;
        build_at(target, "debug", 1, now);
        build_at(target, "aarch64-apple-ios-sim/debug", 30, now);
        build_at(target, "aarch64-linux-android/release", 8, now);
        fs::create_dir_all(target.join("hyuskui/dry-run")).unwrap();
        fs::write(target.join("hyuskui/dry-run/app.aab"), "x").unwrap();
        fs::write(target.join("hyuskui/app-0.1.0-3.aab"), "x").unwrap();

        let builds = builds(target);
        assert_eq!(builds.len(), 3);
        let removed: Vec<String> = plan(target, &builds, &options(7, false), now)
            .iter()
            .map(|r| r.name.clone())
            .collect();
        assert_eq!(
            removed,
            [
                "aarch64-apple-ios-sim/debug",
                "aarch64-linux-android/release",
                "hyuskui/dry-run"
            ]
        );

        let all = plan(target, &builds, &options(7, true), now);
        assert_eq!(
            all.len(),
            4,
            "--all takes every build but never target/hyuskui's bundles"
        );
        assert!(all.iter().all(|r| r.paths.iter().all(|p| !p.ends_with("hyuskui"))));
    }

    #[test]
    fn reads_only_the_root_target_directory() {
        let json = br#"{"packages":[{"metadata":{"x":{"target_directory":"/home/me"}}}],"target_directory":"/app/target","version":1}"#;
        assert_eq!(target_directory(json), Some(PathBuf::from("/app/target")));
        assert_eq!(
            target_directory(br#"{"packages":[{"metadata":{"target_directory":"/home/me"}}]}"#),
            None
        );
    }

    #[test]
    fn deletes_only_in_a_directory_cargo_tagged() {
        let dir = Dir(std::env::temp_dir().join(format!("hyuskui-clean-tag-{}", std::process::id())));
        fs::create_dir_all(&dir.0).unwrap();
        assert!(!is_cargo_target(&dir.0));
        fs::write(
            dir.0.join("CACHEDIR.TAG"),
            "Signature: 8a477f597d28d172789f06886806bc55\n# cargo",
        )
        .unwrap();
        assert!(is_cargo_target(&dir.0));
    }

    /// A unit `<profile>/build/<krate>/<hash>/` compiled by `rustc` from `source`, last written
    /// `days_ago`.
    fn unit_at(build: &Path, krate: &str, hash: &str, rustc: u64, source: &str, days_ago: u64, now: SystemTime) {
        let dir = build.join("build").join(krate).join(hash);
        fs::create_dir_all(dir.join("fingerprint")).unwrap();
        fs::create_dir_all(dir.join("out")).unwrap();
        let then = now - DAY * days_ago as u32;
        let rlib = dir.join(format!("out/lib{krate}-{hash}.rlib"));
        let files = [
            (
                dir.join(format!("fingerprint/lib-{krate}.json")),
                format!(r#"{{"rustc":{rustc},"features":"[]"}}"#),
            ),
            (
                dir.join(format!("out/{krate}-{hash}.d")),
                format!("{}: {source}/src/lib.rs {source}/src/de.rs\n", rlib.display()),
            ),
            (rlib, "x".repeat(1000)),
        ];
        for (file, text) in files {
            fs::write(&file, text).unwrap();
            File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(then)
                .unwrap();
        }
    }

    #[test]
    fn removes_outdated_versions_and_toolchains_inside_a_build_it_keeps() {
        let now = SystemTime::now();
        let dir = Dir(std::env::temp_dir().join(format!("hyuskui-clean-units-{}", std::process::id())));
        let target = &dir.0;
        let build = target.join("debug");
        let registry = "/home/me/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f";
        let zed = "/home/me/.cargo/git/checkouts/zed-a1b2c3d4e5f6a7b8";
        // serde moved from .229 to .230 two weeks ago; .229 was last built then.
        unit_at(
            &build,
            "serde",
            "aaaa",
            1,
            &format!("{registry}/serde-1.0.229"),
            14,
            now,
        );
        unit_at(
            &build,
            "serde",
            "bbbb",
            1,
            &format!("{registry}/serde-1.0.230"),
            14,
            now,
        );
        unit_at(&build, "serde", "cccc", 1, &format!("{registry}/serde-1.0.230"), 1, now);
        // syn 1 and syn 2 are different crates as far as replacing goes: both stay.
        unit_at(&build, "syn", "dddd", 1, &format!("{registry}/syn-1.0.109"), 30, now);
        unit_at(&build, "syn", "eeee", 1, &format!("{registry}/syn-2.0.90"), 1, now);
        // GPUI's git revision moved; the old one is old, the new one current.
        unit_at(
            &build,
            "gpui",
            "ffff",
            1,
            &format!("{zed}/a36d485/crates/gpui"),
            20,
            now,
        );
        unit_at(&build, "gpui", "gggg", 1, &format!("{zed}/b47e596/crates/gpui"), 2, now);
        // A version replaced only yesterday stays until it's --days old.
        unit_at(&build, "log", "hhhh", 1, &format!("{registry}/log-0.4.20"), 1, now);
        unit_at(&build, "log", "iiii", 1, &format!("{registry}/log-0.4.22"), 0, now);
        // Everything an earlier toolchain compiled, a month ago.
        unit_at(&build, "libc", "jjjj", 7, &format!("{registry}/libc-0.2.150"), 30, now);
        unit_at(&build, "tokio", "kkkk", 7, &format!("{registry}/tokio-1.40.0"), 31, now);
        // The app itself has no version to be outdated by.
        unit_at(&build, "my_app", "llll", 1, "/home/me/my_app", 40, now);
        fs::write(build.join(".cargo-lock"), "").unwrap();

        let builds = builds(target);
        assert_eq!(builds.len(), 1, "the build itself is recent, so it stays");
        let removals = plan(target, &builds, &options(7, false), now);
        let mut names: Vec<&str> = removals.iter().map(|r| r.name.as_str()).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "debug (2 crates)",
                "debug/build/gpui a36d485",
                "debug/build/serde 1.0.229"
            ]
        );
        let toolchain = removals.iter().find(|r| r.name == "debug (2 crates)").unwrap();
        assert_eq!(toolchain.paths.len(), 2);
        assert!(toolchain.reason.starts_with("older Rust toolchain"));
        let serde = removals.iter().find(|r| r.name.contains("serde")).unwrap();
        assert_eq!(serde.reason, "replaced by 1.0.230");
        assert_eq!(serde.paths, [build.join("build/serde/aaaa")]);

        let now_too = Options {
            outdated: true,
            ..options(7, false)
        };
        let mut names: Vec<String> = plan(target, &builds, &now_too, now)
            .into_iter()
            .map(|r| r.name)
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "debug (2 crates)",
                "debug/build/gpui a36d485",
                "debug/build/log 0.4.20",
                "debug/build/serde 1.0.229"
            ],
            "--outdated doesn't wait for --days, and still keeps syn 1 and the app"
        );
    }

    #[test]
    fn reads_versions_from_registry_and_git_paths_only() {
        let source = source_of(Path::new(
            "/h/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/wasm-bindgen-0.2.95/src/lib.rs",
        ))
        .unwrap();
        assert_eq!(
            (source.line.as_str(), source.version.as_str()),
            ("wasm-bindgen 0.2", "0.2.95")
        );
        let source = source_of(Path::new(
            "/h/.cargo/git/checkouts/zed-abc/a36d485/crates/gpui/src/lib.rs",
        ))
        .unwrap();
        assert_eq!((source.line.as_str(), source.version.as_str()), ("zed-abc", "a36d485"));
        assert!(source_of(Path::new("/home/me/my_app/src/main.rs")).is_none());
    }
}
