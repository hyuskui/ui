//! Terminal output: coloured status words when stdout is a terminal, and the upload question.

use std::io::{BufRead, IsTerminal, Write};

use anyhow::{Result, bail};

fn paint(code: &str, text: &str) -> String {
    if std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

pub fn green(text: &str) -> String {
    paint("32", text)
}
pub fn yellow(text: &str) -> String {
    paint("33", text)
}
pub fn red(text: &str) -> String {
    paint("31", text)
}
pub fn dim(text: &str) -> String {
    paint("2", text)
}
pub fn bold(text: &str) -> String {
    paint("1", text)
}

/// A finished step: `  ✓ cargo build --release`.
pub fn step(text: &str) {
    println!("  {} {text}", green("✓"));
}

/// A step that is about to run and may take a while.
pub fn doing(text: &str) {
    println!("  {} {text}", dim("…"));
}

/// Asks yes or no before something is sent to a store. `default_yes` is false for anything that
/// reaches users, so a stray Enter doesn't ship it. `--non-interactive` answers yes.
pub fn confirm(question: &str, default_yes: bool, non_interactive: bool) -> Result<bool> {
    if non_interactive {
        return Ok(true);
    }
    if !std::io::stdin().is_terminal() {
        bail!("there's no terminal to ask on; pass --non-interactive to upload without asking");
    }
    let hint = if default_yes { "[Y/n]" } else { "[y/N]" };
    print!("\n  {} {hint} ", bold(question));
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    let answer = answer.trim().to_lowercase();
    Ok(match answer.as_str() {
        "" => default_yes,
        "y" | "yes" => true,
        _ => false,
    })
}

/// Shows a size the way people read it: `38.2 MB`.
pub fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}
