//! `deploy doctor`: whether this computer and project can ship, with one `Fix:` line for each
//! problem. Offline unless `--online`, which adds read-only calls proving the keys work.

use std::path::Path;
use std::process::Command;

use anyhow::Result;
use serde::Serialize;

use crate::config::{self, Project};
use crate::creds;
use crate::play::{self, ServiceAccount};
use crate::signing;
use crate::{DoctorArgs, Options, asc, hot, ios, png, term, tools};

/// Google Play's minimum targetSdk for new apps and updates: API 35 since 31 August 2025. Raise it
/// when Google announces the next one.
const PLAY_MIN_TARGET_SDK: u32 = 35;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
enum Status {
    Ok,
    Warn,
    Fail,
    Skip,
}

#[derive(Serialize)]
struct Check {
    platform: &'static str,
    status: Status,
    label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fix: Option<String>,
}

#[derive(Default)]
struct Report {
    checks: Vec<Check>,
    platform: &'static str,
    /// Rows go out as each check finishes, with a spinner on the next.
    live: bool,
}

impl Report {
    fn push(&mut self, status: Status, label: impl Into<String>, fix: Option<String>) {
        let check = Check {
            platform: self.platform,
            status,
            label: label.into(),
            fix,
        };
        if self.live {
            let first_of_platform = self.checks.last().is_none_or(|c| c.platform != check.platform);
            if first_of_platform {
                term::line("");
                term::line(&format!("  {}", term::bold(platform_title(check.platform))));
            }
            for line in row_lines(&check) {
                term::line(&line);
            }
            term::doing(&format!("checking {}", platform_title(check.platform)));
        }
        self.checks.push(check);
    }
    fn ok(&mut self, label: impl Into<String>) {
        self.push(Status::Ok, label, None);
    }
    fn warn(&mut self, label: impl Into<String>, fix: impl Into<String>) {
        self.push(Status::Warn, label, Some(fix.into()));
    }
    fn fail(&mut self, label: impl Into<String>, fix: impl Into<String>) {
        self.push(Status::Fail, label, Some(fix.into()));
    }
    fn skip(&mut self, label: impl Into<String>) {
        self.push(Status::Skip, label, None);
    }
}

pub fn run(options: &Options, args: &DoctorArgs) -> Result<i32> {
    let project = Project::find(options.path.as_deref());
    let both = !args.ios && !args.android;
    let host = std::env::consts::OS;
    if !args.json {
        term::start(options.non_interactive);
    }
    let mut report = Report {
        live: term::is_live(),
        ..Report::default()
    };
    if report.live {
        unverified_notice(host);
    }

    match &project {
        Ok(p) => {
            if both || args.ios {
                report.platform = "ios";
                if report.live {
                    term::doing("checking iOS");
                }
                check_ios(&mut report, p, options, args.online);
            }
            if both || args.android {
                report.platform = "android";
                if report.live {
                    term::doing("checking Android");
                }
                check_android(&mut report, p, options, args.online);
            }
            report.platform = "dev";
            check_hot(&mut report, p);
        }
        Err(e) => {
            report.platform = "project";
            report.fail(format!("{e:#}"), "run doctor inside the app's crate, or pass --path");
        }
    }

    let failed = report.checks.iter().filter(|c| c.status == Status::Fail).count();
    let warned = report.checks.iter().filter(|c| c.status == Status::Warn).count();
    if args.json {
        let out = serde_json::json!({ "host": host, "verified_host": verified_host(host), "checks": report.checks });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        if report.live {
            // The rows are already out; only the summary is left.
            term::step_done();
        } else {
            print(&report, host);
        }
        term::line("");
        let summary = match (failed, warned) {
            (0, 0) => term::green("  Ready to ship."),
            (0, w) => format!("  {}", term::yellow(&format!("{w} warning{}", plural(w)))),
            (f, w) => format!(
                "  {}, {}",
                term::red(&format!("{f} failed")),
                term::yellow(&format!("{w} warning{}", plural(w)))
            ),
        };
        term::line(&summary);
        term::finish();
    }
    Ok(if failed > 0 { 1 } else { 0 })
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// Hosts the hyuskui maintainers check deploy on. Anything else still runs, marked unverified.
fn verified_host(host: &str) -> bool {
    matches!(host, "macos" | "linux")
}

fn unverified_notice(host: &str) {
    if !verified_host(host) {
        term::line("");
        term::line(&format!(
            "  {} deploy hasn't been checked on {host} yet. Tell us how it went: https://github.com/hyuskui/ui/issues",
            term::yellow("unverified:")
        ));
    }
}

fn platform_title(platform: &str) -> &'static str {
    match platform {
        "ios" => "iOS",
        "android" => "Android",
        "dev" => "Hot reload",
        _ => "Project",
    }
}

/// A check as printed: its status word and label, then its fix, one line per line.
fn row_lines(c: &Check) -> Vec<String> {
    let word = match c.status {
        Status::Ok => term::green("ok  "),
        Status::Warn => term::yellow("warn"),
        Status::Fail => term::red("fail"),
        Status::Skip => term::dim("skip"),
    };
    let mut lines = vec![format!("  {word}  {}", c.label)];
    if let Some(fix) = &c.fix {
        for (i, line) in fix.lines().enumerate() {
            let lead = if i == 0 { "Fix: " } else { "     " };
            lines.push(format!("        {}", term::dim(&format!("{lead}{line}"))));
        }
    }
    lines
}

fn print(report: &Report, host: &str) {
    unverified_notice(host);
    let mut platform = "";
    for c in &report.checks {
        if c.platform != platform {
            platform = c.platform;
            term::line("");
            term::line(&format!("  {}", term::bold(platform_title(platform))));
        }
        for line in row_lines(c) {
            term::line(&line);
        }
    }
}

/// Installed targets for the toolchain the project builds with (its rust-toolchain.toml, if any).
fn rust_targets(project: &Project) -> Option<Vec<String>> {
    let rustup = tools::home()
        .map(|h| h.join(".cargo/bin/rustup"))
        .filter(|p| p.exists())
        .unwrap_or_else(|| "rustup".into());
    let out = tools::output(
        Command::new(rustup)
            .args(["target", "list", "--installed"])
            .current_dir(&project.dir),
    )
    .ok()?;
    Some(out.lines().map(str::to_string).collect())
}

/// A file that holds a password or key: fails when other users can read it. Missing is fine here.
fn private_file(report: &mut Report, label: &str, path: &Path) {
    if path.is_file() && tools::readable_by_others(path) {
        report.fail(
            format!("{label} {} can be read by other users", path.display()),
            format!("chmod 600 {}", path.display()),
        );
    }
}

fn key_file(report: &mut Report, label: &str, path: &Path) -> bool {
    if !path.is_file() {
        report.fail(
            format!("{label}: {} doesn't exist", path.display()),
            "check the path in the env file or variable",
        );
        return false;
    }
    if tools::readable_by_others(path) {
        report.fail(
            format!("{label} can be read by other users"),
            format!("chmod 600 {}", path.display()),
        );
        return false;
    }
    report.ok(format!("{label}, mode 600"));
    true
}

fn check_ios(r: &mut Report, project: &Project, options: &Options, online: bool) {
    if !cfg!(target_os = "macos") {
        r.skip("iOS apps are built and signed on a Mac");
        return;
    }
    let Some(cfg) = &project.ios else {
        r.fail(
            "no [package.metadata.hyuskui.ios] in Cargo.toml",
            "add it; https://ui.hyuskui.com/docs/cli#deploy shows every key",
        );
        return;
    };

    match tools::output(Command::new("xcodebuild").arg("-version")) {
        Ok(v) => {
            let sdk = tools::output(Command::new("xcrun").args(["--sdk", "iphoneos", "--show-sdk-version"]))
                .unwrap_or_default();
            r.ok(format!(
                "{}, iOS SDK {}",
                v.lines().next().unwrap_or("Xcode"),
                sdk.trim()
            ));
        }
        Err(_) => r.fail(
            "Xcode isn't installed or selected",
            "install Xcode from the App Store, then: sudo xcode-select -s /Applications/Xcode.app",
        ),
    }
    match rust_targets(project) {
        Some(t) if t.iter().any(|t| t == "aarch64-apple-ios") => r.ok("rust target aarch64-apple-ios"),
        Some(_) => r.fail(
            "rust target aarch64-apple-ios isn't installed",
            "rustup target add aarch64-apple-ios",
        ),
        None => r.warn(
            "couldn't ask rustup for installed targets",
            "make sure aarch64-apple-ios is installed for the toolchain this project uses",
        ),
    }

    let apple = creds::apple();
    let profile = project
        .profile(&options.profile)
        .ok()
        .and_then(|p| p.ios)
        .unwrap_or_default();
    let bundle_id = cfg.bundle_id.clone().filter(|b| !b.is_empty());
    let team = ios::team(&apple, profile.apple_team_id.as_deref(), cfg);
    let binary = cfg.binary(project).to_string();
    match &bundle_id {
        Some(b) => r.ok(format!("bundle ID {b}, version {}", project.version)),
        None => r.fail("no bundle-id", "set bundle-id in [package.metadata.hyuskui.ios]"),
    }
    match &team {
        Some(t) => r.ok(format!("team {t}")),
        None => r.fail(
            "no Apple team ID",
            format!("set APPLE_TEAM_ID in {} or team-id in [package.metadata.hyuskui.ios]\n(Apple Developer → Membership details → Team ID)", apple.file.display()),
        ),
    }

    match &cfg.info_plist {
        None => r.fail("no info-plist", "set info-plist in [package.metadata.hyuskui.ios]"),
        Some(path) => match plist::from_file::<_, plist::Dictionary>(project.file(path)) {
            Err(e) => r.fail(format!("can't read {path}: {e}"), "check the info-plist path"),
            Ok(info) => {
                let get = |k: &str| info.get(k).and_then(|v| v.as_string()).unwrap_or_default().to_string();
                let mut good = true;
                if let Some(b) = &bundle_id
                    && &get("CFBundleIdentifier") != b
                {
                    good = false;
                    r.fail(
                        format!("{path} says CFBundleIdentifier {}", get("CFBundleIdentifier")),
                        format!("make it {b}"),
                    );
                }
                if get("CFBundleExecutable") != binary {
                    good = false;
                    r.fail(
                        format!("{path} says CFBundleExecutable {}", get("CFBundleExecutable")),
                        format!("make it {binary}, the cargo bin submit builds"),
                    );
                }
                if good {
                    r.ok(format!("{path} matches"));
                }
            }
        },
    }

    match &cfg.assets {
        None => r.fail("no app icon", "add an asset catalog with an AppIcon set (1024×1024, no transparency) and set assets in [package.metadata.hyuskui.ios]"),
        Some(dir) => {
            let set = project.file(dir).join("AppIcon.appiconset");
            let icon = std::fs::read_dir(&set).ok().and_then(|d| {
                d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).find_map(|p| png::read(&p).filter(|i| i.width == 1024 && i.height == 1024).map(|i| (p, i)))
            });
            match icon {
                None => r.fail(format!("no 1024×1024 PNG in {}", set.display()), "App Store Connect needs a 1024×1024 app icon"),
                Some((p, i)) if i.alpha => r.fail(
                    format!("{} has transparency", p.display()),
                    "App Store Connect rejects an icon with an alpha channel; export it without one",
                ),
                Some(_) => r.ok("app icon 1024×1024, no transparency"),
            }
        }
    }
    match &cfg.privacy_manifest {
        Some(p) if project.file(p).is_file() => r.ok(format!("privacy manifest {p}")),
        Some(p) => r.fail(
            format!("{p} doesn't exist"),
            "add a PrivacyInfo.xcprivacy; the template has a minimal one",
        ),
        None => r.warn(
            "no privacy manifest",
            "Apple asks for PrivacyInfo.xcprivacy when an app uses certain APIs; set privacy-manifest",
        ),
    }

    if let Some(team) = &team {
        let identity = signing::distribution_identity(team);
        match &identity {
            Some(i) => r.ok(i.name.clone()),
            None => r.fail(
                format!("no Apple Distribution certificate for team {team} in the keychain"),
                "Xcode → Settings → Accounts → your team → Manage Certificates → + → Apple Distribution",
            ),
        }
        if let (Some(identity), Some(bundle_id)) = (&identity, &bundle_id) {
            let (profiles, why) =
                match crate::ios::allowing_app_entitlements(signing::installed_profiles(), project, cfg) {
                    Ok(found) => found,
                    Err(e) => (Vec::new(), Some(e.to_string())),
                };
            match signing::app_store_profile(&profiles, team, bundle_id, identity) {
                Some(p) if p.days_left() < 30 => r.warn(format!("App Store profile \"{}\" expires in {} days", p.name, p.days_left()), "make a new one before it runs out"),
                Some(p) => {
                    let push = p.entitlements.get("aps-environment").and_then(|v| v.as_string()).map(|e| format!(", push {e}")).unwrap_or_default();
                    r.ok(format!("App Store profile \"{}\"{push}", p.name));
                }
                None => r.fail(
                    match why {
                        Some(why) => format!("no App Store profile for {bundle_id} with that certificate allows the app's entitlements: {why}"),
                        None => format!("no App Store profile for {bundle_id} with that certificate"),
                    },
                    format!(
                        "developer.apple.com → Certificates, IDs & Profiles → Profiles → + → App Store Connect,\nApp ID {bundle_id}, the Apple Distribution certificate; download it and double-click it"
                    ),
                ),
            }
        }
    }

    private_file(r, "credentials file", &apple.file);
    match &apple.key {
        None => r.fail(
            format!("no App Store Connect API key ({} not set)", apple.missing.join(", ")),
            format!(
                "App Store Connect → Users and Access → Integrations → App Store Connect API → Team Keys → +\n(App Manager access). Save the .p8 in {}, chmod 600, and put\nASC_API_KEY_PATH, ASC_API_KEY_ID and ASC_API_KEY_ISSUER_ID in {}",
                creds::config_dir_shown().display(),
                apple.file.display()
            ),
        ),
        Some(key) => {
            if key_file(r, "App Store Connect key", &key.key_path)
                && online {
                    match bundle_id.as_deref().map(|b| asc::find_app(key, b)) {
                        Some(Ok(Some(app))) => r.ok(format!("App Store Connect: \"{}\" (Apple ID {})", app.name, app.id)),
                        Some(Ok(None)) => r.fail("App Store Connect has no app for this bundle ID", "App Store Connect → Apps → + → New App, with this bundle ID"),
                        Some(Err(e)) => r.fail(format!("{e:#}"), "check the key ID, issuer ID and that the key wasn't revoked"),
                        None => {}
                    }
                }
        }
    }
    if apple.asc_app_id.is_none() && profile.asc_app_id.as_deref().is_none_or(str::is_empty) {
        r.warn(
            "no asc-app-id in the submit profile",
            "set it to the app's Apple ID (App Store Connect → App Information) so uploads go to this app",
        );
    }
}

/// What `cargo hyuskui dev` needs to hot reload on the Simulator and Android. Without it dev
/// rebuilds on save, so nothing here fails.
fn check_hot(r: &mut Report, project: &Project) {
    if !hot::is_set_up(project) {
        r.skip("the app isn't set up for hot reload, so dev rebuilds on save");
        return;
    }
    match hot::check_dx(&hot::dx_path()) {
        Ok(()) => r.ok(format!("Dioxus CLI {} for hot reload", hot::DX_VERSION)),
        Err(e) => r.warn(
            format!("{e:#}").split(':').next().unwrap_or("Dioxus CLI").to_string(),
            hot::install_hint(),
        ),
    }
}

fn check_android(r: &mut Report, project: &Project, options: &Options, online: bool) {
    let Some(cfg) = &project.android else {
        r.fail(
            "no [package.metadata.hyuskui.android] in Cargo.toml",
            "add it; https://ui.hyuskui.com/docs/cli#deploy shows every key",
        );
        return;
    };
    let _ = options;

    match tools::any_output(tools::jdk_tool("java").arg("-version")) {
        Some(v) if v.contains("version") => r.ok(format!(
            "JDK {}",
            v.lines().next().unwrap_or("").split('"').nth(1).unwrap_or("?")
        )),
        _ => r.fail("no JDK", "install Android Studio (it bundles one) or set JAVA_HOME"),
    }
    match tools::android_home() {
        None => r.fail("no Android SDK", "install it with Android Studio, or set ANDROID_HOME"),
        Some(sdk) => {
            let ndk = tools::android_ndk(&sdk);
            match &ndk {
                Some(n) => r.ok(format!(
                    "Android SDK, NDK {}",
                    n.file_name().unwrap_or_default().to_string_lossy()
                )),
                None => r.fail(
                    "no Android NDK",
                    "Android Studio → SDK Manager → SDK Tools → NDK (Side by side)",
                ),
            }
        }
    }
    match tools::any_output(tools::cargo().args(["ndk", "--version"])) {
        Some(v) if v.contains("cargo-ndk") || v.contains("cargo ndk") => {
            r.ok(v.lines().next().unwrap_or("cargo-ndk").trim().to_string())
        }
        _ => r.fail("cargo-ndk isn't installed", "cargo install cargo-ndk"),
    }
    if let Some(targets) = rust_targets(project) {
        for abi in cfg.abis() {
            match config::rust_target(&abi) {
                None => r.fail(
                    format!("unknown ABI {abi}"),
                    "use arm64-v8a, armeabi-v7a, x86_64 or x86",
                ),
                Some(t) if targets.iter().any(|x| x == t) => r.ok(format!("rust target {t}")),
                Some(t) => r.fail(
                    format!("rust target {t} isn't installed"),
                    format!("rustup target add {t}"),
                ),
            }
        }
    }

    match cfg.application_id.as_deref().filter(|a| !a.is_empty()) {
        Some(a) => r.ok(format!("application ID {a}, version {}", project.version)),
        None => r.fail(
            "no application-id",
            "set application-id in [package.metadata.hyuskui.android]",
        ),
    }
    let gradle = project.file(cfg.gradle_dir());
    let build_file = ["app/build.gradle.kts", "app/build.gradle"]
        .iter()
        .map(|f| gradle.join(f))
        .find(|p| p.is_file());
    if !gradle.join("gradlew").is_file() {
        r.fail(
            format!("no gradlew in {}", gradle.display()),
            "set gradle-dir to the gradle project (the template's is android/)",
        );
    }
    match build_file.and_then(|f| std::fs::read_to_string(f).ok()) {
        None => r.fail("no app/build.gradle.kts", "the app module must be in <gradle-dir>/app"),
        Some(text) => {
            if text.contains("gradleProperty(\"versionCode\")") || text.contains("findProperty(\"versionCode\")") {
                r.ok("gradle reads -PversionCode and -PversionName");
            } else {
                r.fail(
                    "gradle ignores -PversionCode",
                    "in defaultConfig: versionCode = providers.gradleProperty(\"versionCode\").orNull?.toInt() ?: 1\nand versionName = providers.gradleProperty(\"versionName\").orNull ?: \"0.1.0\"",
                );
            }
            match target_sdk(&text) {
                Some(n) if n >= PLAY_MIN_TARGET_SDK => r.ok(format!(
                    "targetSdk {n} meets Google Play's minimum ({PLAY_MIN_TARGET_SDK})"
                )),
                Some(n) => r.fail(
                    format!("targetSdk {n} is below Google Play's minimum"),
                    format!("raise targetSdk to {PLAY_MIN_TARGET_SDK} or later"),
                ),
                None => r.warn(
                    "couldn't find targetSdk",
                    format!("Google Play needs targetSdk {PLAY_MIN_TARGET_SDK} or later"),
                ),
            }
        }
    }

    let google = creds::google();
    match &google.keystore {
        None => r.fail(
            "no upload keystore",
            format!(
                "set {} in {}\n(new app: keytool -genkeypair -v -keystore upload.jks -alias upload -keyalg RSA -keysize 2048 -validity 10000)",
                google.missing.iter().filter(|m| !m.starts_with("GOOGLE")).copied().collect::<Vec<_>>().join(", "),
                google.file.display()
            ),
        ),
        Some(ks) => {
            if !ks.path.is_file() {
                r.fail(format!("keystore {} doesn't exist", ks.path.display()), "check ANDROID_KEYSTORE");
            } else {
                let mut keytool = tools::jdk_tool("keytool");
                keytool.args(["-list", "-keystore"]).arg(&ks.path).args(["-alias", &ks.alias]);
                let (args, env) = ks.store_password.jdk_arg("-storepass", "HYUSKUI_STOREPASS");
                keytool.args(args);
                if let Some((k, v)) = env {
                    keytool.env(k, v);
                }
                private_file(r, "keystore", &ks.path);
                for secret in [&ks.store_password, &ks.key_password] {
                    if let creds::Secret::File(p) = secret {
                        private_file(r, "password file", p);
                    }
                }
                match tools::output(&mut keytool) {
                    Ok(_) => r.ok(format!("upload keystore, alias {}", ks.alias)),
                    Err(_) => r.fail(format!("keytool couldn't open alias {} in {}", ks.alias, ks.path.display()), "check ANDROID_KEY_ALIAS and the keystore password"),
                }
            }
        }
    }
    private_file(r, "credentials file", &google.file);
    match &google.service_account {
        None => r.fail(
            "no Google Play service account key",
            format!(
                "Google Cloud console → IAM & Admin → Service Accounts → create one → Keys → Add key (JSON);\nthen Play Console → Users and permissions → Invite new users → its email, with release\npermissions for this app. Save the JSON as {}, chmod 600",
                creds::config_dir_shown().join("play-service-account.json").display()
            ),
        ),
        Some(path) => {
            if key_file(r, "Play service account key", path) {
                match ServiceAccount::read(path) {
                    Err(e) => r.fail(format!("{e:#}"), "download a JSON key for a service account"),
                    Ok(account) => {
                        r.ok(format!("service account {}", account.client_email));
                        if online
                            && let Some(package) = cfg.application_id.as_deref() {
                                match play::Client::new(&account, package).and_then(|c| {
                                    let edit = c.insert_edit()?;
                                    let code = edit.highest_version_code();
                                    edit.delete();
                                    code
                                }) {
                                    Ok(code) => r.ok(format!("Google Play sees {package}; highest versionCode {}", code.map_or("none".into(), |c| c.to_string()))),
                                    Err(e) => r.fail(format!("{e:#}"), "give the service account access to this app in Play Console"),
                                }
                            }
                    }
                }
            }
        }
    }
}

pub(crate) fn target_sdk(gradle: &str) -> Option<u32> {
    gradle.lines().find_map(|line| {
        let line = line.trim();
        let rest = line
            .strip_prefix("targetSdkVersion")
            .or_else(|| line.strip_prefix("targetSdk"))?;
        rest.trim_start_matches([' ', '=', '('])
            .split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_target_sdk_in_both_gradle_dialects() {
        assert_eq!(target_sdk("    targetSdk = 36\n"), Some(36));
        assert_eq!(target_sdk("        targetSdkVersion 34\n"), Some(34));
        assert_eq!(target_sdk("minSdk = 26\n"), None);
    }

    #[test]
    fn only_macos_and_linux_are_verified() {
        assert!(verified_host("macos"));
        assert!(verified_host("linux"));
        assert!(!verified_host("windows"));
    }
}
