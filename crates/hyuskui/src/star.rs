//! After the first `init` or `add` that works, asks once whether to star hyuskui/ui on GitHub.
//!
//! It never stars on its own: the user answers y, and the star goes through their own GitHub CLI
//! login (`gh api -X PUT user/starred/hyuskui/ui`). Without `gh`, it prints the link instead. It
//! asks at most once per machine, and never when it can't ask: no terminal, in CI, or with
//! `HYUSKUI_NO_STAR` set.

use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const REPO: &str = "hyuskui/ui";
const URL: &str = "https://github.com/hyuskui/ui";

/// Asks once, if it may. Errors are swallowed: a star prompt must never fail an install.
pub fn ask_once() {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return;
    }
    if std::env::var_os("CI").is_some() || std::env::var_os("HYUSKUI_NO_STAR").is_some() {
        return;
    }
    let Some(marker) = marker() else { return };
    if marker.exists() {
        return;
    }
    // Written first, so an interrupted prompt doesn't come back.
    if let Some(dir) = marker.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::write(&marker, "asked\n").is_err() {
        return;
    }

    println!();
    if !gh_signed_in() {
        println!("Enjoying hyuskui? A star helps others find it: {URL}");
        return;
    }
    print!("Enjoying hyuskui? Star {REPO} on GitHub with your gh login? [y/N] ");
    let _ = io::stdout().flush();
    let mut answer = String::new();
    if io::stdin().lock().read_line(&mut answer).is_err() || !is_yes(&answer) {
        return;
    }
    let starred = Command::new("gh")
        .args(["api", "-X", "PUT", &format!("user/starred/{REPO}"), "--silent"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if starred {
        println!("Starred {REPO}. Thank you!");
    } else {
        println!("Couldn't star it with gh. You can star it here: {URL}");
    }
}

fn is_yes(answer: &str) -> bool {
    matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

/// `gh` is installed and signed in to github.com.
fn gh_signed_in() -> bool {
    Command::new("gh")
        .args(["auth", "status", "--hostname", "github.com"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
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

#[cfg(test)]
mod tests {
    use super::is_yes;

    #[test]
    fn only_yes_stars() {
        for yes in ["y", "Y", "yes", " YES\n"] {
            assert!(is_yes(yes), "{yes:?}");
        }
        for no in ["", "\n", "n", "no", "sure", "yy"] {
            assert!(!is_yes(no), "{no:?}");
        }
    }
}
