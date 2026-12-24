//! `cargo hyuskui clean`: free the disk space old builds hold in the project's target directory.
//!
//! A GPUI app builds for several targets (the Mac, the iOS Simulator, iPhone, Android) in debug and
//! release, and each of those builds keeps gigabytes in `target/` long after you stop using it.
//! `cargo clean` throws all of them away, so the next run of every target starts from nothing.
//! This removes only the builds you haven't built in a while, plus the deploy dry runs, and keeps
//! the .ipa and .aab files `cargo hyuskui deploy` made.

use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Options {
    pub days: u64,
    pub all: bool,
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
    path: PathBuf,
    bytes: u64,
    reason: String,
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

    println!("{}  {}", target.display(), megabytes(total));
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
            "\nEvery build here ran in the last {} day{}; nothing to remove. --days 0 or --all removes more.",
            options.days,
            if options.days == 1 { "" } else { "s" }
        );
        return Ok(());
    }

    let freed: u64 = removals.iter().map(|r| r.bytes).sum();
    println!("\nRemoves {}:", megabytes(freed));
    for r in &removals {
        let name = r.path.strip_prefix(&target).unwrap_or(&r.path).display().to_string();
        println!("  {name:<36} {:>9}  {}", megabytes(r.bytes), r.reason);
    }
    if options.dry_run {
        println!("\nDry run: nothing removed.");
        return Ok(());
    }
    if !options.yes && !confirm("Remove them?")? {
        println!("Nothing removed.");
        return Ok(());
    }
    for r in &removals {
        remove(&r.path).with_context(|| format!("couldn't remove {}", r.path.display()))?;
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
        let stale = build.last_built.is_none_or(|t| t <= cutoff);
        if options.all || stale {
            let reason = match (options.all, build.last_built) {
                (true, _) => "--all".to_string(),
                (false, Some(t)) => format!("last built {}", ago_from(t, now)),
                (false, None) => "never finished a build".to_string(),
            };
            removals.push(Removal {
                path: build.dir.clone(),
                bytes: build.bytes,
                reason,
            });
        }
    }
    // Deploy's dry runs are never uploaded; the real bundles stay for --latest.
    let dry_runs = target.join("hyuskui/dry-run");
    if dry_runs.is_dir() {
        removals.push(Removal {
            bytes: size(&dry_runs),
            path: dry_runs,
            reason: "deploy dry runs".into(),
        });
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
                removals.push(Removal {
                    bytes: size(&entry),
                    path: entry,
                    reason: "--all".into(),
                });
            }
        }
    }
    removals.retain(|r| r.bytes > 0 || r.path.is_dir());
    removals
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
            .map(|r| r.path.strip_prefix(target).unwrap().display().to_string())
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
        assert!(all.iter().all(|r| !r.path.ends_with("hyuskui")));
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
}
