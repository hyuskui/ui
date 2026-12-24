//! Running the tools a store build needs: cargo, xcrun, gradle, the JDK's jarsigner and keytool.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

/// Runs a command and fails with its name if it fails. Its output goes straight to the terminal.
pub fn run(command: &mut Command) -> Result<()> {
    let name = describe(command);
    let status = command.status().with_context(|| format!("couldn't run {name}"))?;
    if !status.success() {
        bail!("{name} failed ({status})");
    }
    Ok(())
}

/// Runs a command and returns its stdout. Fails with its stderr if it fails.
pub fn output(command: &mut Command) -> Result<String> {
    let name = describe(command);
    let out = command
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("couldn't run {name}"))?;
    if !out.status.success() {
        bail!("{name} failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// stdout and stderr together, success or not: for version checks that print to stderr.
pub fn any_output(command: &mut Command) -> Option<String> {
    let out = command.stdin(Stdio::null()).output().ok()?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    Some(text)
}

fn describe(command: &Command) -> String {
    let program = command.get_program().to_string_lossy().into_owned();
    match command.get_args().next() {
        Some(first) => format!("{program} {}", first.to_string_lossy()),
        None => program,
    }
}

/// `cargo`, with ~/.cargo/bin found even when a background shell's PATH lacks it.
pub fn cargo() -> Command {
    let cargo = std::env::var_os("CARGO")
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".cargo/bin/cargo")).filter(|p| p.exists()))
        .unwrap_or_else(|| PathBuf::from("cargo"));
    let mut command = Command::new(cargo);
    without_secrets(&mut command);
    if let Some(bin) = home().map(|h| h.join(".cargo/bin")) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths: Vec<PathBuf> = std::env::split_paths(&path).collect();
        if !paths.contains(&bin) {
            paths.insert(0, bin);
            if let Ok(joined) = std::env::join_paths(paths) {
                command.env("PATH", joined);
            }
        }
    }
    command
}

/// The user's home directory, only when it is an absolute path: an empty or relative HOME would
/// make credential paths resolve inside whatever directory deploy runs in.
pub fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

/// Expands a leading `~` or `$HOME`, as people write paths in env files. None when the path
/// starts from home and there is no home, rather than a path relative to the current directory.
pub fn expand(path: &str) -> Option<PathBuf> {
    for prefix in ["~/", "$HOME/", "${HOME}/"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            return home().map(|h| h.join(rest));
        }
    }
    Some(PathBuf::from(path))
}

/// The JDK gradle and the signing tools use: JAVA_HOME, then Android Studio's bundled one.
pub fn java_home() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("JAVA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.join("bin/java").exists())
    {
        return Some(home);
    }
    let studio = PathBuf::from("/Applications/Android Studio.app/Contents/jbr/Contents/Home");
    if studio.join("bin/java").exists() {
        return Some(studio);
    }
    if cfg!(target_os = "macos") {
        let out = any_output(&mut Command::new("/usr/libexec/java_home"))?;
        let path = PathBuf::from(out.lines().next()?.trim());
        if path.join("bin/java").exists() {
            return Some(path);
        }
    }
    None
}

/// A JDK tool (`java`, `keytool`, `jarsigner`) from [`java_home`], or from PATH.
pub fn jdk_tool(name: &str) -> Command {
    match java_home() {
        Some(home) => Command::new(home.join("bin").join(name)),
        None => Command::new(name),
    }
}

/// ANDROID_HOME, or Android Studio's default SDK location.
pub fn android_home() -> Option<PathBuf> {
    std::env::var_os("ANDROID_HOME")
        .or_else(|| std::env::var_os("ANDROID_SDK_ROOT"))
        .map(PathBuf::from)
        .or_else(|| {
            let default = if cfg!(target_os = "macos") {
                "Library/Android/sdk"
            } else {
                "Android/Sdk"
            };
            home().map(|h| h.join(default))
        })
        .filter(|p| p.is_dir())
}

/// ANDROID_NDK_HOME, or the newest NDK inside the SDK.
pub fn android_ndk(sdk: &Path) -> Option<PathBuf> {
    if let Some(ndk) = std::env::var_os("ANDROID_NDK_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
    {
        return Some(ndk);
    }
    let mut versions: Vec<PathBuf> = std::fs::read_dir(sdk.join("ndk"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    versions.sort_by_key(|p| version_key(&p.file_name().unwrap_or_default().to_string_lossy()));
    versions.pop()
}

/// Sorts `28.0.12433566` after `27.1.1`.
pub fn version_key(text: &str) -> Vec<u64> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter_map(|s| s.parse().ok())
        .collect()
}

/// Whether a key file can be read by anyone but its owner (Unix modes only).
pub fn readable_by_others(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o077 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// The newest file with this extension in `dir`, for `--latest`.
pub fn newest(dir: &Path, extension: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == extension))
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

/// Where submit writes what it builds. A dry run writes apart, so `--latest` never uploads it.
pub fn output_dir(project: &crate::config::Project, dry_run: bool) -> anyhow::Result<PathBuf> {
    let mut dir = project.target_dir()?.join("hyuskui");
    if dry_run {
        dir.push("dry-run");
    }
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Keeps passwords set in the shell away from build tools and every dependency's build script.
pub fn without_secrets(command: &mut Command) {
    for name in [
        "ANDROID_KEYSTORE_PASSWORD",
        "ANDROID_KEY_PASSWORD",
        "HYUSKUI_STOREPASS",
        "HYUSKUI_KEYPASS",
    ] {
        command.env_remove(name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_key_orders_ndk_versions() {
        let mut v = ["28.0.12433566", "27.1.12297006", "26.3.11579264"];
        v.sort_by_key(|s| version_key(s));
        assert_eq!(v.last(), Some(&"28.0.12433566"));
    }

    #[test]
    fn expand_handles_home_forms() {
        let home = home().unwrap();
        assert_eq!(expand("~/a/b"), Some(home.join("a/b")));
        assert_eq!(expand("$HOME/a"), Some(home.join("a")));
        assert_eq!(expand("/abs"), Some(PathBuf::from("/abs")));
    }
}
