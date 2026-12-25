//! `cargo hyuskui deploy`: ship a hyuskui app to the App Store and Google Play from your own
//! computer. It works like `eas submit`, with no hosted service in between: `submit` runs
//! `cargo build --release`, packages and signs the app here, and only the upload talks to Apple or
//! Google, with your own keys.
//!
//! `cargo hyuskui deploy ...` runs this binary (`cargo-hyuskui-deploy`) with the rest of its
//! arguments; `cargo hyuskui-deploy ...` reaches it directly.

mod android;
mod asc;
mod config;
mod creds;
mod dev;
mod doctor;
mod hot;
mod ios;
mod play;
mod png;
mod signing;
mod term;
mod tools;

use std::ffi::OsString;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "cargo hyuskui deploy",
    bin_name = "cargo hyuskui deploy",
    version,
    about = "Ship your app to the App Store and Google Play from your own computer",
    after_help = "Keys stay on your machine: see https://ui.hyuskui.com/docs/cli#deploy"
)]
pub struct Cli {
    /// Project directory (defaults to the nearest Cargo.toml above the current directory)
    #[arg(long, global = true)]
    path: Option<PathBuf>,

    /// Submit profile from [package.metadata.hyuskui.submit.<name>] in Cargo.toml
    #[arg(long, global = true, default_value = "production")]
    profile: String,

    /// Build and sign, then print what would be sent to Apple or Google without sending it
    #[arg(long, global = true)]
    dry_run: bool,

    /// Don't ask before uploading (for CI)
    #[arg(long, global = true)]
    non_interactive: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check that this computer and project can ship to the stores
    Doctor(DoctorArgs),
    /// Run the app on the iOS Simulator, an Android emulator or phone, rebuilding on save (`cargo hyuskui dev`)
    Dev(DevArgs),
    /// Ship to App Store Connect
    Ios {
        #[command(subcommand)]
        command: IosCommand,
    },
    /// Ship to Google Play
    Android {
        #[command(subcommand)]
        command: AndroidCommand,
    },
}

#[derive(Args)]
pub struct DoctorArgs {
    /// Check iOS only
    #[arg(long)]
    pub ios: bool,
    /// Check Android only
    #[arg(long)]
    pub android: bool,
    /// Also make read-only calls to Apple and Google that prove your keys work
    #[arg(long)]
    pub online: bool,
    /// Print the results as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Clone)]
pub struct DevArgs {
    /// Build and open on the iOS Simulator right away
    #[arg(long)]
    pub ios: bool,
    /// Build and open on Android right away
    #[arg(long)]
    pub android: bool,
    /// Build and open on a paired iPhone right away
    #[arg(long)]
    pub iphone: bool,
    /// Which iPhone, by name or UDID, when more than one is paired
    #[arg(long)]
    pub phone: Option<String>,
    /// Make a new iPhone development profile even when one on this Mac fits (after asking)
    #[arg(long)]
    pub new_profile: bool,
    /// A simulator's name or UDID, or an Android serial from `adb devices`
    #[arg(long)]
    pub device: Option<String>,
    /// Don't rebuild when a source file is saved (press w to turn it on)
    #[arg(long)]
    pub no_watch: bool,
    /// Rebuild and relaunch on save even where the app could hot reload (Simulator, Android)
    #[arg(long)]
    pub no_hot: bool,
}

#[derive(Subcommand)]
enum IosCommand {
    /// Build, package, sign and upload to App Store Connect; the build then shows up in TestFlight
    Submit(IosSubmit),
}

#[derive(Args)]
pub struct IosSubmit {
    /// Upload this .ipa as it is, skipping the build
    #[arg(long = "ipa", value_name = "FILE", conflicts_with = "latest")]
    pub file: Option<PathBuf>,
    /// Upload the last .ipa that submit built (in target/hyuskui)
    #[arg(long)]
    pub latest: bool,
    /// CFBundleVersion: a number, or `auto` for one more than the last build App Store Connect has
    #[arg(long, default_value = "auto")]
    pub build_number: String,
    /// Return as soon as the upload finishes, without waiting for Apple to process the build
    #[arg(long)]
    pub no_wait: bool,
}

#[derive(Subcommand)]
enum AndroidCommand {
    /// Build, package, sign and upload to a Google Play track
    Submit(AndroidSubmit),
}

#[derive(Args, Clone)]
pub struct AndroidSubmit {
    /// Upload this .aab as it is, skipping the build
    #[arg(long = "aab", value_name = "FILE", conflicts_with = "latest")]
    pub file: Option<PathBuf>,
    /// Upload the last .aab that submit built (in target/hyuskui)
    #[arg(long)]
    pub latest: bool,
    /// versionCode: a number, or `auto` for one more than the highest on any track
    #[arg(long, default_value = "auto")]
    pub version_code: String,
    /// Track: internal, alpha, beta, production or a custom track's name
    #[arg(long)]
    pub track: Option<String>,
    /// draft, completed, inProgress or halted
    #[arg(long)]
    pub release_status: Option<String>,
    /// Fraction of users for a staged rollout, e.g. 0.1 (implies inProgress)
    #[arg(long)]
    pub rollout: Option<f64>,
    /// Commit without sending the changes for review, for apps Google holds changes on
    #[arg(long)]
    pub changes_not_sent_for_review: bool,
    /// Release notes (en-US)
    #[arg(long, conflicts_with = "notes_file")]
    pub notes: Option<String>,
    /// Read the release notes (en-US) from a file
    #[arg(long)]
    pub notes_file: Option<PathBuf>,
}

/// Global options every command reads.
pub struct Options {
    pub path: Option<PathBuf>,
    pub profile: String,
    pub dry_run: bool,
    pub non_interactive: bool,
}

/// The arguments as clap should see them: `cargo hyuskui deploy` passes `hyuskui-deploy` first, and
/// so does cargo for `cargo hyuskui-deploy`.
fn args() -> Vec<OsString> {
    let mut args: Vec<OsString> = std::env::args_os().collect();
    if args.get(1).is_some_and(|a| a == "hyuskui-deploy") {
        args.remove(1);
    }
    args
}

fn main() {
    let cli = Cli::parse_from(args());
    let options = Options {
        path: cli.path,
        profile: cli.profile,
        dry_run: cli.dry_run,
        non_interactive: cli.non_interactive,
    };
    if matches!(cli.command, Command::Ios { .. } | Command::Android { .. }) {
        term::start(cli.non_interactive);
    }
    let result: Result<i32> = match cli.command {
        Command::Doctor(args) => doctor::run(&options, &args),
        Command::Dev(args) => dev::run(&options, &args),
        Command::Ios {
            command: IosCommand::Submit(args),
        } => ios::submit(&options, &args).map(|()| 0),
        Command::Android {
            command: AndroidCommand::Submit(args),
        } => android::submit(&options, &args).map(|()| 0),
    };
    term::finish();
    match result {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("{} {error:#}", term::red("error:"));
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cli_is_well_formed() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn the_file_to_upload_and_the_project_path_are_separate_flags() {
        let cli = Cli::try_parse_from([
            "cargo-hyuskui-deploy",
            "--path",
            "apps/ios",
            "ios",
            "submit",
            "--ipa",
            "a.ipa",
        ])
        .unwrap();
        assert_eq!(cli.path.as_deref(), Some(std::path::Path::new("apps/ios")));
        let Command::Ios {
            command: IosCommand::Submit(args),
        } = cli.command
        else {
            panic!()
        };
        assert_eq!(args.file.as_deref(), Some(std::path::Path::new("a.ipa")));
        let cli = Cli::try_parse_from(["cargo-hyuskui-deploy", "android", "submit", "--aab", "a.aab"]).unwrap();
        let Command::Android {
            command: AndroidCommand::Submit(args),
        } = cli.command
        else {
            panic!()
        };
        assert_eq!(args.file.as_deref(), Some(std::path::Path::new("a.aab")));
        assert!(cli.path.is_none());
    }

    #[test]
    fn parses_an_android_submit_with_profile_flags() {
        let cli = Cli::try_parse_from([
            "cargo-hyuskui-deploy",
            "android",
            "submit",
            "--track",
            "beta",
            "--rollout",
            "0.2",
            "--profile",
            "preview",
            "--dry-run",
        ])
        .unwrap();
        assert_eq!(cli.profile, "preview");
        assert!(cli.dry_run);
        let Command::Android {
            command: AndroidCommand::Submit(args),
        } = cli.command
        else {
            panic!()
        };
        assert_eq!(args.track.as_deref(), Some("beta"));
        assert_eq!(args.rollout, Some(0.2));
        assert_eq!(args.version_code, "auto");
    }
}
