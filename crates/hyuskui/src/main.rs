//! `cargo hyuskui`: copy hyuskui components into a GPUI project.
//!
//! The crate is `hyuskui` (`cargo install hyuskui`) and the binary is `cargo-hyuskui`, so cargo
//! runs it as a subcommand and passes `hyuskui` as the first argument.

mod clean;
mod new;
mod project;
#[cfg(test)]
mod readme_tests;
mod registry;
mod star;

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

use project::Project;

#[derive(Parser)]
#[command(name = "cargo", bin_name = "cargo")]
enum Cargo {
    Hyuskui(Hyuskui),
}

#[derive(clap::Args)]
#[command(
    version,
    about = "Copy hyuskui components into your GPUI project",
    after_help = "Like hyuskui? Star it on GitHub: https://github.com/hyuskui/ui"
)]
struct Hyuskui {
    /// Project directory (defaults to the nearest Cargo.toml above the current directory)
    #[arg(long, global = true)]
    path: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new app for iPhone and Android, ready for `cargo hyuskui dev`
    New {
        /// The app's folder and crate name, e.g. `field-notes`
        name: String,
        /// Bundle and application ID (default com.example.<name>)
        #[arg(long)]
        id: Option<String>,
        /// The name under the icon (default: from the app name, e.g. Field Notes)
        #[arg(long)]
        display_name: Option<String>,
    },
    /// Add the theme and the src/ui module to your project
    Init,
    /// Copy components into src/ui/ (or src/ios/ and src/android/ for the phone sets)
    Add {
        /// Component names, e.g. `button card`, or `ios/list` and `android/list` for the phone sets
        names: Vec<String>,
        /// Add every component
        #[arg(long, conflicts_with = "names")]
        all: bool,
        /// Replace files that already exist, after warning about any you have edited
        #[arg(long)]
        overwrite: bool,
        /// With --overwrite, replace edited files without asking
        #[arg(long, short, requires = "overwrite")]
        yes: bool,
    },
    /// List available components
    List,
    /// Show how your copy of a component differs from the registry
    Diff {
        /// Component name
        name: String,
    },
    /// Free disk space: remove builds in target/ you haven't built in a while, keeping deploy's bundles
    Clean {
        /// Remove builds not built in this many days (0: every build)
        #[arg(long, default_value_t = 7)]
        days: u64,
        /// Remove every build, like `cargo clean`, but keep deploy's .ipa and .aab files
        #[arg(long)]
        all: bool,
        /// Keep every build; remove only crates from versions and Rust toolchains you've moved past
        #[arg(long, conflicts_with = "all")]
        outdated: bool,
        /// Only show what would be removed
        #[arg(long)]
        dry_run: bool,
        /// Don't ask before removing
        #[arg(long, short)]
        yes: bool,
    },
    /// Run your app on the iOS Simulator, an Android emulator or a phone, rebuilding on save (needs the hyuskui-deploy crate)
    #[command(disable_help_flag = true)]
    Dev {
        /// Passed to `cargo-hyuskui-deploy dev`, e.g. `--android` or `--help`
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Check, build and submit your app to the App Store and Google Play (needs the hyuskui-deploy crate)
    #[command(disable_help_flag = true)]
    Deploy {
        /// Passed to cargo-hyuskui-deploy: `doctor`, `ios submit`, `android submit`, `--help`
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

fn main() {
    let Cargo::Hyuskui(cli) = Cargo::parse();

    if let Err(error) = run(cli) {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

fn run(cli: Hyuskui) -> Result<()> {
    match cli.command {
        Command::New { name, id, display_name } => new::run(&name, &new::Options { id, display_name }),
        Command::Deploy { args } => deploy(cli.path, "deploy", args),
        Command::Dev { args } => deploy(cli.path, "dev", args),
        Command::Clean {
            days,
            all,
            outdated,
            dry_run,
            yes,
        } => clean::run(
            cli.path.as_deref(),
            &clean::Options {
                days,
                all,
                outdated,
                dry_run,
                yes,
            },
        ),
        Command::List => {
            let width = registry::components()
                .chain(registry::ios_components())
                .chain(registry::android_components())
                .map(|item| item.name.len())
                .max()
                .unwrap_or(0);
            for item in registry::components() {
                println!("{:width$}  {}", item.name.replace('_', "-"), item.description);
            }
            println!("\niOS (cargo hyuskui add ios/<name>):");
            for item in registry::ios_components() {
                println!("{:width$}  {}", item.name.replace('_', "-"), item.description);
            }
            println!("\nAndroid (cargo hyuskui add android/<name>):");
            for item in registry::android_components() {
                println!("{:width$}  {}", item.name.replace('_', "-"), item.description);
            }
            Ok(())
        }
        Command::Init => {
            let project = Project::locate(cli.path)?;
            project.init()?;
            project.check_gpui();
            star::ask_once();
            Ok(())
        }
        Command::Add {
            names,
            all,
            overwrite,
            yes,
        } => {
            let names: Vec<String> = if all {
                registry::components().map(|item| item.name.to_string()).collect()
            } else {
                names
            };
            if names.is_empty() {
                bail!("name at least one component, e.g. `cargo hyuskui add button`, or pass --all");
            }
            for name in &names {
                match registry::find(name) {
                    Some(item)
                        if matches!(item.kind, "registry:ui" | "registry:ios" | "registry:android")
                            || item.name == "icons" => {}
                    _ => bail!("unknown component `{name}`. Run `cargo hyuskui list` to see them all."),
                }
            }

            let project = Project::locate(cli.path)?;
            let items: Vec<_> = names
                .iter()
                .map(|name| registry::find(name).expect("checked above"))
                .collect();
            if overwrite && !yes {
                confirm_overwrite(&project, &items)?;
            }
            project.init()?;
            for item in &items {
                project.add(item, overwrite)?;
            }
            project.add_crates(&items)?;
            project.check_gpui();
            star::ask_once();
            Ok(())
        }
        Command::Diff { name } => {
            let Some(item) = registry::find(&name) else {
                bail!("unknown component `{name}`. Run `cargo hyuskui list` to see them all.");
            };
            Project::locate(cli.path)?.diff(item)
        }
    }
}

/// Components are yours to edit, so `--overwrite` names the files you changed and asks before
/// replacing them. Without a terminal to ask on, it stops unless `--yes` is passed.
fn confirm_overwrite(project: &Project, items: &[&registry::Item]) -> Result<()> {
    use std::io::{BufRead, IsTerminal, Write};

    let mut edited: Vec<&str> = Vec::new();
    for item in items {
        for target in project.edited_files(item) {
            if !edited.contains(&target) {
                edited.push(target);
            }
        }
    }
    if edited.is_empty() {
        return Ok(());
    }
    eprintln!(
        "warning: --overwrite will replace {} file(s) you have edited:",
        edited.len()
    );
    for target in &edited {
        eprintln!("  {target}");
    }
    eprintln!("Your changes in them will be lost. `cargo hyuskui diff <name>` shows what they are.");
    if !std::io::stdin().is_terminal() {
        bail!("nothing was replaced. Pass --yes to replace the edited files anyway.");
    }
    eprint!("Replace them? [y/N] ");
    std::io::stderr().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    if matches!(answer.trim(), "y" | "Y" | "yes" | "Yes") {
        return Ok(());
    }
    bail!("nothing was replaced.");
}

/// Runs the separate `hyuskui-deploy` crate, so `cargo hyuskui` stays small for people who only
/// copy components. Its exit code becomes ours.
/// Runs `cargo-hyuskui-deploy`, which holds `deploy` and `dev`; `dev` is its `dev` subcommand.
fn deploy(path: Option<PathBuf>, which: &str, args: Vec<String>) -> Result<()> {
    clean::warn_if_low(path.as_deref().unwrap_or(Path::new(".")));
    let mut command = std::process::Command::new("cargo-hyuskui-deploy");
    command.arg("hyuskui-deploy");
    if which == "dev" {
        command.arg("dev");
    }
    if let Some(path) = path {
        command.arg("--path").arg(path);
    }
    command.args(args);
    match command.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            bail!("{which} lives in the hyuskui-deploy crate. Install it with:\n\n    cargo install hyuskui-deploy\n")
        }
        Err(e) => Err(e.into()),
    }
}
