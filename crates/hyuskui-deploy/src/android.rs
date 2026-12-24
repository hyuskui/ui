//! `deploy android submit`: cargo ndk builds the Rust library for each ABI, gradle packages the
//! .aab, jarsigner signs it with your upload key, and the Play Developer API puts it on a track.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::config::{AndroidConfig, Project};
use crate::creds::{self, Keystore};
use crate::play::{self, ServiceAccount};
use crate::term::{self, step};
use crate::{AndroidSubmit, Options, tools};

const STATUSES: [&str; 4] = ["draft", "completed", "inProgress", "halted"];

/// The track and release settings after flags override the submit profile.
#[derive(Debug, PartialEq)]
pub struct Release {
    pub track: String,
    pub status: String,
    pub rollout: Option<f64>,
    pub changes_not_sent_for_review: bool,
}

pub fn resolve(args: &AndroidSubmit, profile: &crate::config::AndroidSubmitProfile) -> Result<Release> {
    let track = args
        .track
        .clone()
        .or(profile.track.clone())
        .unwrap_or_else(|| "internal".into());
    // A status given on the command line that can't take a rollout drops the profile's rollout.
    let flag_without_rollout = matches!(args.release_status.as_deref(), Some("completed" | "draft"));
    let rollout = args
        .rollout
        .or(if flag_without_rollout { None } else { profile.rollout });
    let status = args
        .release_status
        .clone()
        .or(profile.release_status.clone())
        .unwrap_or_else(|| if rollout.is_some() { "inProgress" } else { "completed" }.into());
    if !STATUSES.contains(&status.as_str()) {
        bail!("--release-status is one of {}, not `{status}`", STATUSES.join(", "));
    }
    if let Some(f) = rollout {
        if !(f > 0.0 && f < 1.0) {
            bail!("--rollout is a fraction between 0 and 1, like 0.1; to release to everyone, leave it out");
        }
        if status != "inProgress" && status != "halted" {
            bail!("a staged rollout needs --release-status inProgress (or halted), not {status}");
        }
    } else if status == "inProgress" || status == "halted" {
        bail!("--release-status {status} is a staged rollout; give it a fraction with --rollout, like 0.1");
    }
    Ok(Release {
        track,
        status,
        rollout,
        changes_not_sent_for_review: args.changes_not_sent_for_review
            || profile.changes_not_sent_for_review.unwrap_or(false),
    })
}

pub fn submit(options: &Options, args: &AndroidSubmit) -> Result<()> {
    let project = Project::find(options.path.as_deref())?;
    let android = project.android()?;
    let package = android
        .application_id
        .clone()
        .filter(|a| !a.is_empty())
        .context("set application-id in [package.metadata.hyuskui.android]")?;
    let profile = project.profile(&options.profile)?.android.unwrap_or_default();
    let release = resolve(args, &profile)?;
    let notes = match (&args.notes, &args.notes_file) {
        (Some(n), _) => Some(n.clone()),
        (None, Some(f)) => Some(std::fs::read_to_string(f).with_context(|| format!("couldn't read {}", f.display()))?),
        _ => None,
    };
    let google = creds::google();
    let account = match &google.service_account {
        Some(path) => Some(ServiceAccount::read(path)?),
        None if options.dry_run => None,
        None => bail!(
            "no Google Play service account key: set GOOGLE_SERVICE_ACCOUNT_KEY_PATH (env or {}). Run `cargo hyuskui deploy doctor` for the steps.",
            google.file.display()
        ),
    };

    println!(
        "\n  {} {}",
        term::bold(&package),
        term::dim(&format!("profile {}", options.profile))
    );
    // One client for the whole run: auto version codes read through it before building.
    let client = match &account {
        Some(a) if !options.dry_run => Some(play::Client::new(a, &package)?),
        _ => None,
    };

    let (aab, version_code) = match (&args.file, args.latest) {
        (Some(path), _) => (path.clone(), None),
        (None, true) => {
            let dir = project.target_dir()?.join("hyuskui");
            let aab = tools::newest(&dir, "aab")
                .with_context(|| format!("no .aab in {} yet; run submit without --latest", dir.display()))?;
            (aab, None)
        }
        (None, false) => {
            let keystore = google.keystore.as_ref().with_context(|| {
                format!(
                    "no upload keystore: set {} (env or {})",
                    google.missing.join(", "),
                    google.file.display()
                )
            })?;
            let code = match args.version_code.as_str() {
                "auto" => match &client {
                    Some(c) => {
                        let edit = c.insert_edit()?;
                        let highest = edit.highest_version_code();
                        edit.delete();
                        let next = highest?.map_or(1, |n| n + 1);
                        step(&format!("versionCode {next} (Google Play's highest plus one)"));
                        next
                    }
                    None => {
                        println!(
                            "  {} --version-code auto asks Google Play; this dry run uses 1",
                            term::dim("note:")
                        );
                        1
                    }
                },
                n => n
                    .parse::<u64>()
                    .map_err(|_| anyhow::anyhow!("--version-code takes a number or `auto`, not `{n}`"))?,
            };
            (build(&project, android, keystore, code, options.dry_run)?, Some(code))
        }
    };
    if !aab.is_file() {
        bail!("{} doesn't exist", aab.display());
    }

    let size = std::fs::metadata(&aab)?.len();
    let to_users = release.track == "production" && release.status != "draft";
    println!(
        "\n  {}",
        term::bold(&format!("Upload to Google Play's {} track?", release.track))
    );
    println!("    {}  {}", term::dim("app     "), package);
    println!(
        "    {}  {} ({})",
        term::dim("file    "),
        aab.display(),
        term::megabytes(size)
    );
    if let Some(code) = version_code {
        println!("    {}  {} ({code})", term::dim("version "), project.version);
    }
    let status = match release.rollout {
        Some(f) => format!("{} to {}% of users", release.status, (f * 100.0).round()),
        None => release.status.clone(),
    };
    println!("    {}  {status}", term::dim("release "));
    if to_users {
        println!(
            "    {}",
            term::yellow("This reaches people who have the app from Google Play.")
        );
    }

    if options.dry_run {
        println!(
            "\n  {} nothing sent. Would call the Play Developer API:",
            term::yellow("dry run:")
        );
        println!(
            "    POST edits  →  upload the bundle  →  PUT tracks/{} ({status})  →  commit",
            release.track
        );
        return Ok(());
    }
    if !term::confirm("Upload?", !to_users, options.non_interactive)? {
        println!("  Not uploaded. The .aab is at {}", aab.display());
        return Ok(());
    }

    // A fresh token: a cold build can outlast the one made before it (they last an hour).
    drop(client);
    let client = play::Client::new(account.as_ref().context("no Play service account")?, &package)?;
    let edit = client.insert_edit()?;
    let result = (|| -> Result<u64> {
        term::doing(&format!("uploading {}", term::megabytes(size)));
        let code = edit.upload_bundle(&aab)?;
        step(&format!("uploaded versionCode {code}"));
        let name = format!("{} ({code})", project.version);
        let body = play::release(code, &name, &release.status, release.rollout, notes.as_deref());
        edit.set_track(&release.track, &body)?;
        Ok(code)
    })();
    match result {
        Ok(code) => {
            if let Err(e) = edit.commit(release.changes_not_sent_for_review) {
                edit.delete();
                return Err(e.context("Google Play didn't take the release; nothing changed on the track"));
            }
            step(&format!(
                "versionCode {code} is on the {} track ({status})",
                release.track
            ));
            Ok(())
        }
        Err(e) => {
            edit.delete();
            Err(e)
        }
    }
}

/// Builds and signs the .aab, and returns its path.
fn build(
    project: &Project,
    android: &AndroidConfig,
    keystore: &Keystore,
    version_code: u64,
    dry_run: bool,
) -> Result<PathBuf> {
    let sdk = tools::android_home().context("no Android SDK: set ANDROID_HOME")?;
    let ndk = tools::android_ndk(&sdk)
        .context("no Android NDK: install one with the SDK Manager, or set ANDROID_NDK_HOME")?;
    let gradle_dir = project.file(android.gradle_dir());
    let jni_libs = gradle_dir.join("app/src/main/jniLibs");

    let mut ndk_build = tools::cargo();
    ndk_build.arg("ndk");
    for abi in android.abis() {
        ndk_build.args(["-t", &abi]);
    }
    ndk_build
        .args(["--platform", &android.min_sdk().to_string(), "-o"])
        .arg(&jni_libs)
        .args(["build", "--release"])
        .env("ANDROID_HOME", &sdk)
        .env("ANDROID_NDK_HOME", &ndk)
        .current_dir(&project.dir);
    tools::without_secrets(&mut ndk_build);
    term::doing(&format!("cargo ndk -t {} build --release", android.abis().join(" -t ")));
    tools::run(&mut ndk_build)?;
    step("cargo build --release");

    let mut gradle = Command::new(gradle_dir.join(if cfg!(windows) { "gradlew.bat" } else { "gradlew" }));
    gradle
        .args(["-q", "bundleRelease"])
        .arg(format!("-PversionCode={version_code}"))
        .arg(format!("-PversionName={}", project.version))
        .env("ANDROID_HOME", &sdk)
        .current_dir(&gradle_dir);
    tools::without_secrets(&mut gradle);
    if let Some(dir) = gpui_mobile_dir(project)? {
        gradle.arg(format!("-PgpuiMobileDir={}", dir.display()));
    }
    if let Some(java) = tools::java_home() {
        gradle.env("JAVA_HOME", java);
    }
    term::doing("gradlew bundleRelease");
    tools::run(&mut gradle)?;
    let built = gradle_dir.join("app/build/outputs/bundle/release/app-release.aab");
    if !built.is_file() {
        bail!(
            "gradle made no {}; is the app module in {}/app?",
            built.display(),
            android.gradle_dir()
        );
    }

    let out_dir = tools::output_dir(project, dry_run)?;
    let finished = out_dir.join(format!("{}-{}-{version_code}.aab", project.name, project.version));
    // Signed under another name and renamed once verified, so --latest never finds an unsigned bundle.
    let aab = finished.with_extension("aab.part");
    std::fs::copy(&built, &aab)?;
    step(&format!("packaged {} ({version_code})", project.version));

    let mut jarsigner = tools::jdk_tool("jarsigner");
    jarsigner.args(["-keystore"]).arg(&keystore.path);
    for (secret, flag, env) in [
        (&keystore.store_password, "-storepass", "HYUSKUI_STOREPASS"),
        (&keystore.key_password, "-keypass", "HYUSKUI_KEYPASS"),
    ] {
        let (args, child_env) = secret.jdk_arg(flag, env);
        jarsigner.args(args);
        if let Some((k, v)) = child_env {
            jarsigner.env(k, v);
        }
    }
    jarsigner
        .args(["-sigalg", "SHA256withRSA", "-digestalg", "SHA-256"])
        .arg(&aab)
        .arg(&keystore.alias);
    tools::output(&mut jarsigner)
        .context("jarsigner couldn't sign the bundle; check the keystore, alias and password")?;
    let verified = tools::output(tools::jdk_tool("jarsigner").arg("-verify").arg(&aab))?;
    if !verified.contains("jar verified") {
        bail!("the signed bundle doesn't verify: {}", verified.trim());
    }
    std::fs::rename(&aab, &finished)?;
    step(&format!("signed with the upload key `{}`", keystore.alias));
    Ok(finished)
}

/// gpui-mobile ships the Java host classes inside its crate; gradle takes them from the checkout
/// cargo resolved, so the Java and the Rust come from the same revision. None if the app doesn't
/// use gpui-mobile.
fn gpui_mobile_dir(project: &Project) -> Result<Option<PathBuf>> {
    let out = tools::output(
        tools::cargo()
            .args([
                "metadata",
                "--format-version",
                "1",
                "--filter-platform",
                "aarch64-linux-android",
            ])
            .current_dir(&project.dir),
    )?;
    let meta: serde_json::Value = serde_json::from_str(&out)?;
    Ok(meta["packages"]
        .as_array()
        .and_then(|ps| ps.iter().find(|p| p["name"] == "gpui-mobile"))
        .and_then(|p| p["manifest_path"].as_str())
        .and_then(|m| PathBuf::from(m).parent().map(|d| d.to_path_buf())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AndroidSubmitProfile;

    fn args() -> AndroidSubmit {
        AndroidSubmit {
            file: None,
            latest: false,
            version_code: "auto".into(),
            track: None,
            release_status: None,
            rollout: None,
            changes_not_sent_for_review: false,
            notes: None,
            notes_file: None,
        }
    }

    #[test]
    fn a_staged_status_needs_a_rollout() {
        let mut a = args();
        a.release_status = Some("inProgress".into());
        assert!(resolve(&a, &AndroidSubmitProfile::default()).is_err());
        a.release_status = Some("halted".into());
        assert!(resolve(&a, &AndroidSubmitProfile::default()).is_err());
    }

    #[test]
    fn a_completed_flag_overrides_the_profile_rollout() {
        let profile = AndroidSubmitProfile {
            rollout: Some(0.5),
            ..Default::default()
        };
        let mut a = args();
        a.release_status = Some("completed".into());
        let r = resolve(&a, &profile).unwrap();
        assert_eq!((r.status.as_str(), r.rollout), ("completed", None));
        // Without the flag the profile's rollout stands.
        let r = resolve(&args(), &profile).unwrap();
        assert_eq!((r.status.as_str(), r.rollout), ("inProgress", Some(0.5)));
    }

    #[test]
    fn defaults_to_a_completed_internal_release() {
        let r = resolve(&args(), &AndroidSubmitProfile::default()).unwrap();
        assert_eq!(
            r,
            Release {
                track: "internal".into(),
                status: "completed".into(),
                rollout: None,
                changes_not_sent_for_review: false
            }
        );
    }

    #[test]
    fn flags_override_the_profile_and_rollout_implies_in_progress() {
        let profile = AndroidSubmitProfile {
            track: Some("production".into()),
            release_status: Some("draft".into()),
            ..Default::default()
        };
        assert_eq!(resolve(&args(), &profile).unwrap().status, "draft");
        let mut a = args();
        a.track = Some("beta".into());
        a.rollout = Some(0.2);
        let r = resolve(&a, &AndroidSubmitProfile::default()).unwrap();
        assert_eq!((r.track.as_str(), r.status.as_str()), ("beta", "inProgress"));
    }

    #[test]
    fn rejects_nonsense() {
        let mut a = args();
        a.release_status = Some("live".into());
        assert!(resolve(&a, &AndroidSubmitProfile::default()).is_err());
        let mut a = args();
        a.rollout = Some(1.5);
        assert!(resolve(&a, &AndroidSubmitProfile::default()).is_err());
        let mut a = args();
        a.rollout = Some(0.5);
        a.release_status = Some("completed".into());
        assert!(resolve(&a, &AndroidSubmitProfile::default()).is_err());
    }
}
