//! Hot reload for `cargo hyuskui dev` on the iOS Simulator and Android: the Dioxus CLI's
//! `dx serve --hot-patch` builds the app, launches it, and on each save compiles only what changed
//! and patches it into the running app, which keeps its state. GPUI's `hot-reload` feature takes
//! the patches. An iPhone keeps rebuilding on save.
//!
//! A patch is native code the app loads from whatever answers on dx's port, and dx doesn't
//! authenticate it. On the Simulator the port is on this Mac. On Android every app on the device
//! can listen on loopback ports, so before dx starts and while the app runs, [`guard_android`]
//! checks that only adb's reverse forward holds the port, and stops the app and dx if anything else
//! does. GPUI on Android also refuses patches outside dx's session directory, which apps can't
//! write to.
//!
//! dx reads a Dioxus.toml. [`write_config`] writes it, with a dev Info.plist, AndroidManifest.xml
//! and activity in dev/, from the app's own ios/ and android/ files, so permissions, URL schemes
//! and Gradle dependencies added there reach the hot build too. A Dioxus.toml without the
//! generated header is the developer's own, and is used as it is.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};

use crate::config::Project;
use crate::term::{self, red};
use crate::{android, doctor, ios, tools};

/// The Dioxus CLI release whose patch format GPUI 0.3 reads.
pub const DX_VERSION: &str = "0.7.10";

/// adbd's uid: the owner of `adb reverse`'s listener on the device.
const ADB_UID: &str = "2000";

/// Device, port and dev app of each dx session on Android, ended again when dx or dev ends.
static FORWARDS: std::sync::Mutex<Vec<(String, u16, String)>> = std::sync::Mutex::new(Vec::new());

/// Ends what dx's Android sessions left: dev calls it when it quits.
pub fn remove_forwards() {
    for (serial, port, app_id) in FORWARDS.lock().unwrap().drain(..) {
        end_session(&serial, port, &app_id);
    }
}

/// Stops the dev app first, so it can't connect to whatever takes the port next, then removes
/// dx's forward.
fn end_session(serial: &str, port: u16, app_id: &str) {
    tools::any_output(android_adb().args(["-s", serial, "shell", "am", "force-stop", app_id]));
    tools::any_output(android_adb().args(["-s", serial, "reverse", "--remove", &format!("tcp:{port}")]));
}

/// The first line of a Dioxus.toml dev writes, which it may then rewrite.
const GENERATED: &str = "# Written by cargo hyuskui dev for hot reload";

/// The activity dx launches; dev/MainActivity.kt makes it a subclass of the app's own.
const DX_ACTIVITY: &str = "dev.dioxus.main.MainActivity";

/// What dev needs to hot reload a project.
#[derive(Debug, Clone)]
pub struct Hot {
    pub dx: PathBuf,
    /// The bin dx builds and patches (src/dev.rs in the template).
    pub bin: String,
    /// The dev build's own application ID, from Dioxus.toml.
    pub app_id: String,
}

/// $DX, or where `cargo install dioxus-cli` puts it. Homebrew's `dx` is Deno's, another program.
pub fn dx_path() -> PathBuf {
    std::env::var_os("DX")
        .map(PathBuf::from)
        .or_else(|| tools::home().map(|h| h.join(".cargo/bin/dx")))
        .unwrap_or_else(|| PathBuf::from("dx"))
}

pub fn install_hint() -> String {
    format!("cargo install dioxus-cli --version {DX_VERSION} --locked")
}

/// Fails with what to do when dx is missing or another version.
pub fn check_dx(dx: &Path) -> Result<()> {
    let version = tools::any_output(Command::new(dx).arg("--version")).unwrap_or_default();
    if !version.starts_with(&format!("dioxus {DX_VERSION}")) {
        if version.is_empty() {
            bail!("hot reload needs the Dioxus CLI {DX_VERSION}: {}", install_hint());
        }
        bail!(
            "hot reload needs the Dioxus CLI {DX_VERSION}, and {} is {}: {}",
            tools::tilde(dx),
            version.trim(),
            install_hint()
        );
    }
    Ok(())
}

/// Whether this crate is set up for hot reload, as `cargo hyuskui new` makes it, and dx is there.
pub fn check(project: &Project) -> Result<Hot> {
    let manifest = std::fs::read_to_string(project.file("Cargo.toml"))?;
    let bin = dev_bin(&manifest)
        .context("Cargo.toml has no hot-reload feature and src/dev.rs bin (apps from `cargo hyuskui new` have both)")?;
    let dx = dx_path();
    check_dx(&dx)?;
    let app_id = write_config(project, &bin)?;
    Ok(Hot { dx, bin, app_id })
}

/// Writes Dioxus.toml and dev/ for the hot build, unless the Dioxus.toml is the developer's own.
/// Returns the dev build's app ID: the app's own with `.dev`, so it installs next to it.
pub fn write_config(project: &Project, bin: &str) -> Result<String> {
    let path = project.file("Dioxus.toml");
    if let Ok(own) = std::fs::read_to_string(&path)
        && !own.starts_with(GENERATED)
    {
        return bundle_id(&own).context("Dioxus.toml has no [bundle] identifier");
    }
    let base = match (&project.ios, &project.android) {
        (Some(_), _) => ios::bundle_id(project)?,
        (None, Some(a)) => a
            .application_id
            .clone()
            .context("set application-id in [package.metadata.hyuskui.android]")?,
        (None, None) => bail!("Cargo.toml has no [package.metadata.hyuskui.ios] or .android"),
    };
    let app_id = format!("{base}.dev");
    let name = display_name(project);
    let mut application = vec![format!("name = {}", toml_str(&name))];
    let mut android_section = String::new();
    if let Some(info) = project.ios.as_ref().and_then(|i| i.info_plist.as_deref()) {
        let plist = dev_info_plist(&project.file(info), bin, &app_id, &name)?;
        write_if_changed(&project.file("dev/Info.plist"), &plist)?;
        application.push("ios_info_plist = \"dev/Info.plist\"".into());
    }
    if let Some(config) = &project.android {
        let gradle = project.file(config.gradle_dir()).join("app");
        let manifest = std::fs::read_to_string(gradle.join("src/main/AndroidManifest.xml"))
            .context("couldn't read the app's AndroidManifest.xml")?;
        let (manifest, activity) = dev_manifest(&manifest, bin, &format!("{name} dev"))?;
        write_if_changed(&project.file("dev/AndroidManifest.xml"), &manifest)?;
        write_if_changed(
            &project.file("dev/MainActivity.kt"),
            &format!(
                "// Written by cargo hyuskui dev: the activity dx launches, as the app's own.\npackage dev.dioxus.main\n\nclass MainActivity : {activity}()\n"
            ),
        )?;
        application.push("android_manifest = \"dev/AndroidManifest.xml\"".into());
        application.push("android_main_activity = \"dev/MainActivity.kt\"".into());
        let build = ["build.gradle.kts", "build.gradle"]
            .iter()
            .find_map(|f| std::fs::read_to_string(gradle.join(f)).ok())
            .unwrap_or_default();
        let sdk = doctor::target_sdk(&build).unwrap_or(36);
        let deps: Vec<String> = gradle_dependencies(&build).iter().map(|d| toml_str(d)).collect();
        android_section = format!(
            "\n[android]\nlib_name = {}\nmin_sdk = {}\ntarget_sdk = {sdk}\ncompile_sdk = {sdk}\ngradle_dependencies = [{}]\n",
            toml_str(bin),
            config.min_sdk(),
            deps.join(", ")
        );
    }
    let text = format!(
        "{GENERATED}, from Cargo.toml, ios/ and android/.\n# Edit those instead: dev rewrites this file and dev/. Remove this header to keep your own.\n\n[application]\n{}\n\n[bundle]\nidentifier = {}\npublisher = {}\n{android_section}",
        application.join("\n"),
        toml_str(&app_id),
        toml_str(&name),
    );
    write_if_changed(&path, &text)?;
    Ok(app_id)
}

/// The name under the icon: the Info.plist's, else the Android app_name string, else the crate's.
fn display_name(project: &Project) -> String {
    let from_plist = project
        .ios
        .as_ref()
        .and_then(|i| i.info_plist.as_deref())
        .and_then(|p| plist::from_file::<_, plist::Dictionary>(project.file(p)).ok())
        .and_then(|d| {
            d.get("CFBundleDisplayName")
                .and_then(|v| v.as_string())
                .map(str::to_string)
        });
    let from_strings = project.android.as_ref().and_then(|a| {
        let file = project.file(a.gradle_dir()).join("app/src/main/res/values/strings.xml");
        let strings = std::fs::read_to_string(file).ok()?;
        let rest = &strings[strings.find("name=\"app_name\"")?..];
        let value = &rest[rest.find('>')? + 1..];
        Some(value[..value.find('<')?].trim().to_string())
    });
    from_plist.or(from_strings).unwrap_or_else(|| project.name.clone())
}

/// The app's Info.plist as the dev build's: dx's executable, the dev app ID and name.
fn dev_info_plist(path: &Path, bin: &str, app_id: &str, name: &str) -> Result<String> {
    let mut info: plist::Dictionary =
        plist::from_file(path).with_context(|| format!("couldn't read {}", path.display()))?;
    info.insert("CFBundleExecutable".into(), bin.into());
    info.insert("CFBundleIdentifier".into(), app_id.into());
    info.insert("CFBundleDisplayName".into(), format!("{name} dev").into());
    let mut out = Vec::new();
    plist::to_writer_xml(&mut out, &info)?;
    Ok(String::from_utf8(out)?)
}

/// The app's manifest as the dev build's: dx's activity and library, the dev label, no icon
/// (dx's Gradle project has its own), and the INTERNET permission dx's server needs. Returns it
/// and the app's activity class, which dx's subclasses.
fn dev_manifest(manifest: &str, bin: &str, label: &str) -> Result<(String, String)> {
    let at = manifest
        .find("<activity")
        .context("the AndroidManifest.xml has no activity")?;
    let (activity, _) = attribute(&manifest[at..], "android:name").context("the activity has no android:name")?;
    if activity.starts_with('.') {
        bail!("hot reload needs the activity's full class name in AndroidManifest.xml, not {activity}");
    }
    let tail = manifest[at..].replacen(&format!("\"{activity}\""), &format!("\"{DX_ACTIVITY}\""), 1);
    let mut out = format!("{}{tail}", &manifest[..at]);
    for icon in ["android:icon", "android:roundIcon"] {
        while let Some((value, _)) = attribute(&out, icon) {
            let with_space = format!(" {icon}=\"{value}\"");
            let bare = format!("{icon}=\"{value}\"");
            out = if out.contains(&with_space) {
                out.replacen(&with_space, "", 1)
            } else {
                out.replacen(&bare, "", 1)
            };
        }
    }
    if let Some((old, _)) = attribute(&out, "android:label") {
        out = out.replacen(
            &format!("android:label=\"{old}\""),
            &format!("android:label=\"{label}\""),
            1,
        );
    }
    if let Some(meta) = out.find("android.app.lib_name") {
        let (old, _) = attribute(&out[meta..], "android:value").context("lib_name has no value")?;
        let tail = out[meta..].replacen(
            &format!("android:value=\"{old}\""),
            &format!("android:value=\"{bin}\""),
            1,
        );
        out = format!("{}{tail}", &out[..meta]);
    }
    if !out.contains("android.permission.INTERNET") {
        let open = out.find("<manifest").context("no <manifest> element")?;
        let end = open + out[open..].find('>').context("no <manifest> element")? + 1;
        out.insert_str(
            end,
            "\n    <!-- dx's development server, through adb reverse. -->\n    <uses-permission android:name=\"android.permission.INTERNET\" />",
        );
    }
    Ok((out, activity))
}

/// The first `name="value"` in `text`: its value and the text from it on.
fn attribute<'a>(text: &'a str, name: &str) -> Option<(String, &'a str)> {
    let key = format!("{name}=\"");
    let start = text.find(&key)?;
    let value = &text[start + key.len()..];
    Some((value[..value.find('"')?].to_string(), &text[start..]))
}

/// `implementation("group:name:version")` lines, in either Gradle dialect.
fn gradle_dependencies(build: &str) -> Vec<String> {
    build
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("implementation")?;
            let rest = rest.trim_start_matches(['(', ' ']);
            let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'')?;
            let value = &rest[1..];
            Some(value[..value.find(quote)?].to_string()).filter(|v| v.matches(':').count() >= 2)
        })
        .collect()
}

fn toml_str(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// dx restarts its build when its configuration changes, so files are only written when they do.
fn write_if_changed(path: &Path, text: &str) -> Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text).with_context(|| format!("couldn't write {}", path.display()))
}

/// Whether the crate has the template's hot reload setup, whatever dx is installed.
pub fn is_set_up(project: &Project) -> bool {
    std::fs::read_to_string(project.file("Cargo.toml")).is_ok_and(|m| dev_bin(&m).is_some())
}

/// The bin that compiles src/dev.rs and needs the hot-reload feature, if the crate has both.
fn dev_bin(manifest: &str) -> Option<String> {
    let value: toml::Value = toml::from_str(manifest).ok()?;
    value.get("features")?.get("hot-reload")?;
    value.get("bin")?.as_array()?.iter().find_map(|bin| {
        let path = bin.get("path")?.as_str()?;
        let needs = bin.get("required-features")?.as_array()?;
        (path == "src/dev.rs" && needs.iter().any(|f| f.as_str() == Some("hot-reload")))
            .then(|| bin.get("name")?.as_str().map(str::to_string))
            .flatten()
    })
}

fn bundle_id(dioxus: &str) -> Option<String> {
    let value: toml::Value = toml::from_str(dioxus).ok()?;
    Some(value.get("bundle")?.get("identifier")?.as_str()?.to_string())
}

/// A port nothing on this computer listens on.
pub fn free_port() -> Result<u16> {
    Ok(TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port())
}

/// `dx serve --hot-patch` for one platform, without its own interface: dev shows its output.
pub fn serve(project: &Project, hot: &Hot, platform: &str, port: u16) -> Command {
    let mut dx = Command::new(&hot.dx);
    dx.args(["serve", "--hot-patch", "--platform", platform, "--bin", &hot.bin])
        .args(["--features", "hot-reload", "--open", "false", "--interactive", "false"])
        .args(["--port", &port.to_string()])
        .current_dir(&project.dir);
    tools::without_secrets(&mut dx);
    dx
}

/// dx generates its own Gradle project for Android and launches `dev.dioxus.main.MainActivity`
/// (dev/MainActivity.kt, a subclass of the app's activity). Gives that project the app's Java and
/// gpui-mobile's, and the app's theme, then makes sure the port is free on the device.
pub fn prepare_android(project: &Project, hot: &Hot, serial: &str, port: u16) -> Result<()> {
    let config = project.android()?;
    let app = project
        .target_dir()?
        .join("dx")
        .join(&hot.bin)
        .join("debug/android/app/app");
    let main = app.join("src/main");
    let java = main.join("java");
    let gpui_mobile = android::gpui_mobile_dir(project)?.context("the app doesn't depend on gpui-mobile")?;
    link_packages(&gpui_mobile.join("src/android/java"), &java)?;
    let own = project.file(config.gradle_dir()).join("app/src/main");
    link_packages(&own.join("java"), &java)?;
    // dx writes its own styles.xml and colors.xml, so the app's go in under other names.
    let values = main.join("res/values");
    std::fs::create_dir_all(&values)?;
    for name in ["styles.xml", "colors.xml"] {
        let from = own.join("res/values").join(name);
        if from.is_file() {
            std::fs::copy(&from, values.join(format!("app_{name}")))?;
        }
    }
    // dx reads the linker's arguments while cargo links the app; when cargo finds it up to date
    // it doesn't link, and dx stops with "Missing linker args for fat link".
    // Only src/dev.rs: it is the dev bin's root, so cargo relinks, and no other build reads it, so
    // the iOS build dev may be watching doesn't rebuild.
    if let Ok(f) = std::fs::OpenOptions::new()
        .append(true)
        .open(project.file("src/dev.rs"))
    {
        let _ = f.set_modified(SystemTime::now());
    }
    // Gradle repackages in place and keeps an old, larger library's space in the APK, which can
    // then no longer fit on an emulator.
    let _ = std::fs::remove_dir_all(app.join("build/outputs/apk"));

    let adb = |args: &[&str]| tools::any_output(android_adb().args(["-s", serial]).args(args));
    // A forward left by an earlier dx would pass for this one's; dx sets up its own.
    adb(&["reverse", "--remove", &format!("tcp:{port}")]);
    adb(&["shell", "am", "force-stop", &hot.app_id]);
    match port_listeners(serial, port) {
        None => bail!("couldn't read which apps listen on port {port} on {serial}, so hot reload didn't start"),
        Some(uids) if !uids.is_empty() => bail!(
            "something on {serial} already listens on port {port} (uid {}). It could send the app code to run; stop it and press a again",
            uids.join(" ")
        ),
        Some(_) => Ok(()),
    }
}

/// Links each package directory two levels down (`dev/gpui`, `dev/hyuskui`) into `to`, so several
/// sources can share a top-level package like `dev`.
fn link_packages(from: &Path, to: &Path) -> Result<()> {
    let Ok(tops) = std::fs::read_dir(from) else {
        return Ok(());
    };
    for top in tops.flatten().filter(|e| e.path().is_dir()) {
        for package in std::fs::read_dir(top.path())?.flatten() {
            let link = to.join(top.file_name()).join(package.file_name());
            std::fs::create_dir_all(link.parent().unwrap())?;
            let _ = std::fs::remove_file(&link);
            let _ = std::fs::remove_dir_all(&link);
            #[cfg(unix)]
            std::os::unix::fs::symlink(package.path(), &link)
                .with_context(|| format!("couldn't link {}", link.display()))?;
        }
    }
    Ok(())
}

fn android_adb() -> Command {
    match tools::android_home() {
        Some(sdk) => Command::new(sdk.join("platform-tools/adb")),
        None => Command::new("adb"),
    }
}

/// The environment dx needs to build for Android and reach one device.
pub fn android_env(command: &mut Command, serial: &str) -> Result<()> {
    let sdk = tools::android_home().context("no Android SDK: set ANDROID_HOME")?;
    let ndk = tools::android_ndk(&sdk).context("no Android NDK: install one with the SDK Manager")?;
    command
        .env("ANDROID_HOME", &sdk)
        .env("ANDROID_NDK_HOME", &ndk)
        .env("ANDROID_SERIAL", serial)
        .args(["--device", serial]);
    if let Some(java) = tools::java_home() {
        command.env("JAVA_HOME", java);
    }
    Ok(())
}

/// The uids listening on `port` on the device, or None when its socket tables can't be read.
fn port_listeners(serial: &str, port: u16) -> Option<Vec<String>> {
    // Each table on its own, checked by exit status and header, so a failed or partial read
    // counts as unreadable rather than as no listeners.
    let shell = |cmd: &str| tools::output(android_adb().args(["-s", serial, "shell", cmd])).ok();
    let tcp = shell("cat /proc/net/tcp")?;
    let tcp6 = shell("if [ -e /proc/net/tcp6 ]; then cat /proc/net/tcp6; else echo absent; fi")?;
    let read = |t: &str| t.contains("local_address");
    (read(&tcp) && (tcp6.trim() == "absent" || read(&tcp6))).then(|| listeners(&format!("{tcp}\n{tcp6}"), port))
}

/// Parses /proc/net/tcp{,6}: rows in state 0A (LISTEN) whose local port is `port`.
fn listeners(tables: &str, port: u16) -> Vec<String> {
    let suffix = format!(":{port:04X}");
    let mut uids: Vec<String> = tables
        .lines()
        .filter_map(|line| {
            let cols: Vec<&str> = line.split_whitespace().collect();
            (cols.len() > 7 && cols[3] == "0A" && cols[1].ends_with(&suffix)).then(|| cols[7].to_string())
        })
        .collect();
    uids.sort();
    uids.dedup();
    uids
}

/// From dx's start and while `running` says it runs: every second, stops dx (with `stop`) and the
/// app if an app other than adb listens on the port, if the tables can't be read, or if the app
/// runs without dx's reverse forward.
pub fn guard_android(
    serial: String,
    port: u16,
    app_id: String,
    running: impl Fn() -> bool + Send + 'static,
    stop: impl Fn() + Send + 'static,
) {
    FORWARDS.lock().unwrap().push((serial.clone(), port, app_id.clone()));
    std::thread::spawn(move || {
        let adb = |args: &[&str]| tools::any_output(android_adb().args(["-s", &serial]).args(args));
        let mut first = true;
        while running() {
            if !std::mem::take(&mut first) {
                std::thread::sleep(Duration::from_secs(1));
            }
            let mut problem = None;
            let mut uids = None;
            for _ in 0..3 {
                uids = port_listeners(&serial, port);
                if uids.is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_secs(1));
            }
            match uids {
                None => problem = Some("the device's listening ports can't be read".to_string()),
                Some(u) if u.iter().any(|uid| uid != ADB_UID) => {
                    problem = Some(format!("an app (uid {}) listens on device port {port}", u.join(" ")))
                }
                Some(_) => {
                    let running = adb(&["shell", "pidof", &app_id]).is_some_and(|p| !p.trim().is_empty());
                    let reversed = adb(&["reverse", "--list"]).is_some_and(|l| {
                        l.lines()
                            .any(|line| line.trim_end().ends_with(&format!(" tcp:{port} tcp:{port}")))
                    });
                    if running && !reversed {
                        problem = Some(format!(
                            "the app runs, but dx's adb reverse for port {port} isn't in place"
                        ));
                    }
                }
            }
            if let Some(problem) = problem {
                term::line(&format!(
                    "  {} stopped Android hot reload: {problem}. The app could load code from it",
                    red("✗")
                ));
                adb(&["shell", "am", "force-stop", &app_id]);
                stop();
                break;
            }
        }
        // However dx ended, the app is stopped and dx's forward removed; a later session uses
        // another port.
        end_session(&serial, port, &app_id);
        FORWARDS.lock().unwrap().retain(|f| (&f.0, f.1) != (&serial, port));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_dev_bin_only_with_the_feature() {
        let with = r#"
[package]
name = "a"
[[bin]]
name = "a"
path = "src/main.rs"
[[bin]]
name = "a_dev"
path = "src/dev.rs"
required-features = ["hot-reload"]
[features]
hot-reload = ["gpui/hot-reload"]
"#;
        assert_eq!(dev_bin(with).as_deref(), Some("a_dev"));
        assert_eq!(
            dev_bin(&with.replace("[features]\nhot-reload = [\"gpui/hot-reload\"]", "")),
            None
        );
        assert_eq!(dev_bin("[package]\nname = \"a\"\n"), None);
    }

    #[test]
    fn reads_the_dev_app_id() {
        assert_eq!(
            bundle_id("[application]\nname = \"A\"\n\n[bundle]\nidentifier = \"com.example.a.dev\"\n").as_deref(),
            Some("com.example.a.dev")
        );
    }

    #[test]
    fn the_dev_manifest_launches_dx_activity_and_library() {
        let manifest = r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.CAMERA" />
    <application
        android:label="@string/app_name"
        android:icon="@mipmap/ic_launcher"
        android:roundIcon="@mipmap/ic_launcher">
        <activity android:name="dev.hyuskui.app.HyuskuiActivity" android:exported="true">
            <meta-data android:name="android.app.lib_name" android:value="a" />
        </activity>
    </application>
</manifest>"#;
        let (out, activity) = dev_manifest(manifest, "a_dev", "A dev").unwrap();
        assert_eq!(activity, "dev.hyuskui.app.HyuskuiActivity");
        assert!(out.contains(r#"android:name="dev.dioxus.main.MainActivity""#));
        assert!(out.contains(r#"android:value="a_dev""#));
        assert!(out.contains(r#"android:label="A dev""#));
        assert!(
            out.contains("android.permission.CAMERA"),
            "the app's own permissions stay"
        );
        assert!(out.contains("android.permission.INTERNET"));
        assert!(!out.contains("android:icon") && !out.contains("android:roundIcon"));
        let relative = manifest.replace("dev.hyuskui.app.HyuskuiActivity", ".Main");
        assert!(dev_manifest(&relative, "a_dev", "A dev").is_err());
    }

    #[test]
    fn reads_gradle_dependencies_in_both_dialects() {
        let build = "dependencies {\n    implementation(\"androidx.core:core-splashscreen:1.0.1\")\n    implementation 'com.google.firebase:firebase-messaging:24.0.0'\n    implementation(project(\":lib\"))\n}";
        assert_eq!(
            gradle_dependencies(build),
            vec![
                "androidx.core:core-splashscreen:1.0.1",
                "com.google.firebase:firebase-messaging:24.0.0"
            ]
        );
    }

    #[test]
    fn lists_only_listeners_on_the_port() {
        // 8092 is 0x1F9C. The second row listens on another port; the third is an open connection.
        let tables = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:1F9C 00000000:0000 0A 00000000:00000000 00:00000000 00000000  2000        0 1
   1: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000 10123        0 2
   2: 0100007F:1F9C 0100007F:9A12 01 00000000:00000000 00:00000000 00000000 10200        0 3
   0: 00000000000000000000000001000000:1F9C 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000 10321 0 4";
        assert_eq!(listeners(tables, 8092), vec!["10321".to_string(), "2000".to_string()]);
        assert!(listeners(tables, 9000).is_empty());
    }
}
