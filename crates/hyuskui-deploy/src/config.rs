//! The app's settings, read from `[package.metadata.hyuskui]` in its Cargo.toml. Nothing secret
//! lives here; keys come from [`crate::creds`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::tools;

#[derive(Debug, Default, Deserialize)]
struct Manifest {
    package: Option<Package>,
}

#[derive(Debug, Default, Deserialize)]
struct Package {
    name: String,
    version: Option<toml::Value>,
    metadata: Option<Metadata>,
}

#[derive(Debug, Default, Deserialize)]
struct Metadata {
    hyuskui: Option<Hyuskui>,
}

#[derive(Debug, Default, Deserialize)]
struct Hyuskui {
    ios: Option<IosConfig>,
    android: Option<AndroidConfig>,
    #[serde(default)]
    submit: BTreeMap<String, SubmitProfile>,
    #[serde(default)]
    dev: DevConfig,
}

/// `[package.metadata.hyuskui.dev]`, for `cargo hyuskui dev`. Unknown keys are allowed here so an
/// older deploy still reads a newer Cargo.toml.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DevConfig {
    /// The crate that builds the iOS app, when it isn't this one, e.g. `"../ios"`.
    pub ios: Option<String>,
    /// The crate that builds the Android app, when it isn't this one.
    pub android: Option<String>,
    /// Added to the application ID of dev builds so they install next to the store build, whose
    /// signature a debug build can't replace. `""` installs over it instead. Default `.preview`.
    pub android_id_suffix: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct IosConfig {
    pub bundle_id: Option<String>,
    /// Apple team ID. `APPLE_TEAM_ID` (env or asc.env) wins, so a public repo can leave it blank.
    pub team_id: Option<String>,
    /// The cargo bin to ship; defaults to the package name.
    pub binary: Option<String>,
    pub info_plist: Option<String>,
    /// An asset catalog with an `AppIcon` set, compiled with actool.
    pub assets: Option<String>,
    pub privacy_manifest: Option<String>,
    /// Entitlements to sign with, such as `com.apple.developer.associated-domains` with your
    /// domains. The provisioning profile only says which are allowed, and lists some as `*`.
    pub entitlements: Option<String>,
    pub deployment_target: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct AndroidConfig {
    pub application_id: Option<String>,
    /// The gradle project, with the app module in `app/`.
    pub gradle_dir: Option<String>,
    pub abis: Option<Vec<String>>,
    /// The API level cargo ndk builds against (`--platform`).
    pub min_sdk: Option<u32>,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct SubmitProfile {
    pub ios: Option<IosSubmitProfile>,
    pub android: Option<AndroidSubmitProfile>,
}

/// The `ios` part of a submit profile; the names follow eas.json in kebab-case.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct IosSubmitProfile {
    pub asc_app_id: Option<String>,
    pub apple_team_id: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct AndroidSubmitProfile {
    pub track: Option<String>,
    pub release_status: Option<String>,
    pub rollout: Option<f64>,
    pub changes_not_sent_for_review: Option<bool>,
}

/// Everything deploy knows about the project before looking at keys.
#[derive(Debug, Clone)]
pub struct Project {
    pub dir: PathBuf,
    pub name: String,
    pub version: String,
    pub ios: Option<IosConfig>,
    pub android: Option<AndroidConfig>,
    pub profiles: BTreeMap<String, SubmitProfile>,
    pub dev: DevConfig,
}

impl Project {
    /// Reads `--path`, or the nearest Cargo.toml above the current directory.
    pub fn find(path: Option<&Path>) -> Result<Project> {
        let start = match path {
            Some(p) => p.to_path_buf(),
            None => std::env::current_dir()?,
        };
        let dir = start
            .ancestors()
            .find(|d| d.join("Cargo.toml").is_file())
            .with_context(|| format!("no Cargo.toml in {} or above it", start.display()))?
            .to_path_buf();
        let text = std::fs::read_to_string(dir.join("Cargo.toml"))?;
        Project::parse(dir, &text)
    }

    pub fn parse(dir: PathBuf, text: &str) -> Result<Project> {
        let manifest: Manifest = toml::from_str(text).context("couldn't read Cargo.toml")?;
        let Some(package) = manifest.package else {
            bail!(
                "{} is a workspace; pass --path to the app's own crate",
                dir.join("Cargo.toml").display()
            );
        };
        let version = match package.version {
            Some(toml::Value::String(v)) => v,
            Some(_) => bail!("deploy needs a literal version in Cargo.toml, not version.workspace"),
            None => "0.1.0".to_string(),
        };
        let hyuskui = package.metadata.and_then(|m| m.hyuskui).unwrap_or_default();
        Ok(Project {
            dir,
            name: package.name,
            version,
            ios: hyuskui.ios,
            android: hyuskui.android,
            profiles: hyuskui.submit,
            dev: hyuskui.dev,
        })
    }

    pub fn ios(&self) -> Result<&IosConfig> {
        self.ios
            .as_ref()
            .context("Cargo.toml has no [package.metadata.hyuskui.ios]; the hyuskui template shows the keys it needs")
    }

    pub fn android(&self) -> Result<&AndroidConfig> {
        self.android.as_ref().context(
            "Cargo.toml has no [package.metadata.hyuskui.android]; the hyuskui template shows the keys it needs",
        )
    }

    /// A submit profile. `production` may be missing (then everything is a default); any other
    /// name must exist, so a typo doesn't ship with defaults.
    pub fn profile(&self, name: &str) -> Result<SubmitProfile> {
        match self.profiles.get(name) {
            Some(p) => Ok(p.clone()),
            None if name == "production" => Ok(SubmitProfile::default()),
            None => {
                let known: Vec<&str> = self.profiles.keys().map(String::as_str).collect();
                bail!("no submit profile `{name}` in Cargo.toml (known: {})", known.join(", "))
            }
        }
    }

    /// The crate that builds for iOS: this one, or the one `dev.ios` points to.
    pub fn for_ios(&self) -> Result<Project> {
        self.for_platform(self.ios.is_some(), self.dev.ios.as_deref(), "ios")
    }

    /// The crate that builds for Android: this one, or the one `dev.android` points to.
    pub fn for_android(&self) -> Result<Project> {
        self.for_platform(self.android.is_some(), self.dev.android.as_deref(), "android")
    }

    fn for_platform(&self, here: bool, other: Option<&str>, platform: &str) -> Result<Project> {
        if here {
            return Project::find(Some(&self.dir));
        }
        let Some(other) = other else {
            bail!(
                "{} has no [package.metadata.hyuskui.{platform}]. If another crate builds it, point to it with\n\n    [package.metadata.hyuskui.dev]\n    {platform} = \"../{platform}\"\n",
                self.dir.join("Cargo.toml").display()
            );
        };
        let project = Project::find(Some(&self.file(other)))?;
        let has = if platform == "ios" {
            project.ios.is_some()
        } else {
            project.android.is_some()
        };
        if !has {
            bail!(
                "dev.{platform} points to {}, which has no [package.metadata.hyuskui.{platform}]",
                project.dir.display()
            );
        }
        Ok(project)
    }

    pub fn file(&self, relative: &str) -> PathBuf {
        self.dir.join(relative)
    }

    /// Where cargo puts its output, honouring CARGO_TARGET_DIR and .cargo/config.
    pub fn target_dir(&self) -> Result<PathBuf> {
        let out = tools::output(
            tools::cargo()
                .args(["metadata", "--format-version", "1", "--no-deps"])
                .current_dir(&self.dir),
        )?;
        let meta: serde_json::Value = serde_json::from_str(&out)?;
        let dir = meta["target_directory"]
            .as_str()
            .context("cargo metadata has no target_directory")?;
        Ok(PathBuf::from(dir))
    }
}

impl IosConfig {
    pub fn binary<'a>(&'a self, project: &'a Project) -> &'a str {
        self.binary.as_deref().unwrap_or(&project.name)
    }
    pub fn deployment_target(&self) -> &str {
        self.deployment_target.as_deref().unwrap_or("15.0")
    }
}

impl AndroidConfig {
    pub fn gradle_dir(&self) -> &str {
        self.gradle_dir.as_deref().unwrap_or("android")
    }
    pub fn abis(&self) -> Vec<String> {
        self.abis.clone().unwrap_or_else(|| vec!["arm64-v8a".to_string()])
    }
    pub fn min_sdk(&self) -> u32 {
        self.min_sdk.unwrap_or(26)
    }
}

/// The Rust target cargo ndk builds for an Android ABI.
pub fn rust_target(abi: &str) -> Option<&'static str> {
    Some(match abi {
        "arm64-v8a" => "aarch64-linux-android",
        "armeabi-v7a" => "armv7-linux-androideabi",
        "x86_64" => "x86_64-linux-android",
        "x86" => "i686-linux-android",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = r#"
[package]
name = "myapp"
version = "0.2.0"
edition = "2024"

[package.metadata.hyuskui.ios]
bundle-id = "com.example.myapp"
team-id = ""
binary = "myapp"
info-plist = "ios/Info.plist"
assets = "ios/Assets.xcassets"
privacy-manifest = "ios/PrivacyInfo.xcprivacy"
deployment-target = "15.0"

[package.metadata.hyuskui.android]
application-id = "com.example.myapp"
gradle-dir = "android"
abis = ["arm64-v8a"]
min-sdk = 26

[package.metadata.hyuskui.submit.production.ios]
asc-app-id = "1234567890"

[package.metadata.hyuskui.submit.production.android]
track = "internal"
release-status = "completed"

[package.metadata.hyuskui.submit.preview.android]
track = "alpha"
rollout = 0.5
"#;

    #[test]
    fn reads_the_template_metadata() {
        let p = Project::parse(PathBuf::from("/app"), TEMPLATE).unwrap();
        assert_eq!(p.version, "0.2.0");
        let ios = p.ios().unwrap();
        assert_eq!(ios.bundle_id.as_deref(), Some("com.example.myapp"));
        assert_eq!(ios.binary(&p), "myapp");
        assert_eq!(p.android().unwrap().abis(), vec!["arm64-v8a"]);
        let prod = p.profile("production").unwrap();
        assert_eq!(prod.ios.unwrap().asc_app_id.as_deref(), Some("1234567890"));
        assert_eq!(p.profile("preview").unwrap().android.unwrap().rollout, Some(0.5));
    }

    #[test]
    fn an_unknown_profile_is_an_error_but_production_defaults() {
        let p = Project::parse(PathBuf::from("/app"), "[package]\nname = \"a\"\nversion = \"1.0.0\"\n").unwrap();
        assert!(p.profile("production").is_ok());
        assert!(p.profile("prod").is_err());
        assert!(p.ios().is_err());
    }

    #[test]
    fn a_misspelt_key_is_an_error() {
        let text = "[package]\nname = \"a\"\nversion = \"1.0.0\"\n[package.metadata.hyuskui.ios]\nbundleid = \"x\"\n";
        assert!(Project::parse(PathBuf::from("/app"), text).is_err());
    }

    #[test]
    fn reads_dev_settings_and_ignores_keys_it_doesnt_know() {
        let text = "[package]\nname = \"a\"\nversion = \"1.0.0\"\n[package.metadata.hyuskui.dev]\nios = \"../ios\"\nandroid-id-suffix = \"\"\nsomething-newer = 1\n";
        let p = Project::parse(PathBuf::from("/app"), text).unwrap();
        assert_eq!(p.dev.ios.as_deref(), Some("../ios"));
        assert_eq!(p.dev.android_id_suffix.as_deref(), Some(""));
    }

    #[test]
    fn maps_abis_to_rust_targets() {
        assert_eq!(rust_target("arm64-v8a"), Some("aarch64-linux-android"));
        assert_eq!(rust_target("mips"), None);
    }
}
