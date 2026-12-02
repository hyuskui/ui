//! After the first `init` or `add` that works, prints one line asking for a star on GitHub.
//!
//! It only prints a link: the CLI never stars anything itself. The line shows at most once per
//! machine, and never without a terminal, in CI, or with `HYUSKUI_NO_STAR` set.

use std::io::{self, IsTerminal};
use std::path::PathBuf;

pub const URL: &str = "https://github.com/hyuskui/ui";

/// Prints the line once, if it may. Errors are ignored: it must never fail a command.
pub fn ask_once() {
    if !io::stdout().is_terminal() {
        return;
    }
    if std::env::var_os("CI").is_some() || std::env::var_os("HYUSKUI_NO_STAR").is_some() {
        return;
    }
    let Some(marker) = marker() else { return };
    if marker.exists() {
        return;
    }
    if let Some(dir) = marker.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::write(&marker, "asked\n").is_err() {
        return;
    }
    println!();
    println!("Enjoying hyuskui? A star on GitHub helps others find it: {URL}");
}

/// Where "already asked" is remembered: hyuskui's folder in the user's config directory.
fn marker() -> Option<PathBuf> {
    let config = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    }?;
    Some(config.join("hyuskui").join("asked-star"))
}
