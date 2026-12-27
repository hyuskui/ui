//! Finding what signs a build: an Apple Distribution identity and an App Store provisioning profile
//! for `deploy ios submit`, or an Apple Development identity and a development profile that lists
//! the phone for `dev`. Read-only; `asc.rs` makes a development profile when none fits.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use anyhow::{Context, Result, bail};

use crate::tools;

/// A code signing identity in the keychain.
#[derive(Debug, Clone)]
pub struct Identity {
    /// SHA-1 of the certificate, upper-case hex, as `security find-identity` prints it.
    pub sha1: String,
    pub name: String,
}

impl Identity {
    pub fn is_distribution(&self) -> bool {
        self.name.starts_with("Apple Distribution:") || self.name.starts_with("iPhone Distribution:")
    }
    pub fn is_development(&self) -> bool {
        self.name.starts_with("Apple Development:") || self.name.starts_with("iPhone Developer:")
    }
    /// The team in a distribution identity's name. A development identity's parentheses hold the
    /// person's ID instead, so match those by certificate.
    pub fn team(&self) -> Option<&str> {
        let open = self.name.rfind('(')?;
        self.name[open + 1..].strip_suffix(')')
    }
}

/// Parses `security find-identity -v -p codesigning`.
pub fn parse_identities(text: &str) -> Vec<Identity> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            let (_, rest) = line.split_once(") ")?;
            let (sha1, name) = rest.split_once(' ')?;
            let name = name.trim().strip_prefix('"')?.strip_suffix('"')?;
            (sha1.len() == 40).then(|| Identity {
                sha1: sha1.to_string(),
                name: name.to_string(),
            })
        })
        .collect()
}

pub fn identities() -> Vec<Identity> {
    tools::output(Command::new("security").args(["find-identity", "-v", "-p", "codesigning"]))
        .map(|t| parse_identities(&t))
        .unwrap_or_default()
}

/// The Apple Distribution identity for a team.
pub fn distribution_identity(team: &str) -> Option<Identity> {
    identities()
        .into_iter()
        .find(|i| i.is_distribution() && i.team() == Some(team))
}

/// A decoded provisioning profile.
#[derive(Debug, Clone)]
pub struct Profile {
    pub path: PathBuf,
    pub name: String,
    pub app_id: String,
    pub expires: SystemTime,
    pub has_devices: bool,
    /// UDIDs in ProvisionedDevices.
    pub devices: Vec<String>,
    pub all_devices: bool,
    pub cert_sha1s: Vec<String>,
    pub entitlements: plist::Dictionary,
}

impl Profile {
    pub fn decode(path: &Path) -> Result<Profile> {
        let xml = tools::output(Command::new("security").args(["cms", "-D", "-i"]).arg(path))?;
        Profile::from_plist(path, xml.as_bytes())
    }

    pub fn from_plist(path: &Path, bytes: &[u8]) -> Result<Profile> {
        let root: plist::Dictionary = plist::from_bytes(bytes).context("not a provisioning profile")?;
        let entitlements = root
            .get("Entitlements")
            .and_then(|v| v.as_dictionary())
            .cloned()
            .unwrap_or_default();
        let app_id = entitlements
            .get("application-identifier")
            .and_then(|v| v.as_string())
            .unwrap_or_default()
            .to_string();
        let expires = root
            .get("ExpirationDate")
            .and_then(|v| v.as_date())
            .map(SystemTime::from)
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let cert_sha1s = root
            .get("DeveloperCertificates")
            .and_then(|v| v.as_array())
            .map(|certs| {
                certs
                    .iter()
                    .filter_map(|c| c.as_data())
                    .map(|der| sha1_smol::Sha1::from(der).digest().to_string().to_uppercase())
                    .collect()
            })
            .unwrap_or_default();
        let devices: Vec<String> = root
            .get("ProvisionedDevices")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|d| d.as_string()).map(str::to_string).collect())
            .unwrap_or_default();
        Ok(Profile {
            path: path.to_path_buf(),
            name: root
                .get("Name")
                .and_then(|v| v.as_string())
                .unwrap_or_default()
                .to_string(),
            app_id,
            expires,
            has_devices: !devices.is_empty(),
            devices,
            all_devices: root
                .get("ProvisionsAllDevices")
                .and_then(|v| v.as_boolean())
                .unwrap_or(false),
            cert_sha1s,
            entitlements,
        })
    }

    fn debuggable(&self) -> bool {
        self.entitlements
            .get("get-task-allow")
            .and_then(|v| v.as_boolean())
            .unwrap_or(false)
    }

    /// App Store profiles list no devices and don't allow debugging.
    pub fn is_app_store(&self) -> bool {
        !self.has_devices && !self.all_devices && !self.debuggable()
    }

    /// Development profiles list devices and allow debugging.
    pub fn is_development(&self) -> bool {
        self.has_devices && self.debuggable()
    }

    pub fn covers(&self, team: &str, bundle_id: &str) -> bool {
        let Some(id) = self.app_id.strip_prefix(&format!("{team}.")) else {
            return false;
        };
        id == bundle_id || id == "*" || id.strip_suffix('*').is_some_and(|prefix| bundle_id.starts_with(prefix))
    }

    pub fn expired(&self) -> bool {
        self.expires <= SystemTime::now()
    }

    pub fn days_left(&self) -> i64 {
        match self.expires.duration_since(SystemTime::now()) {
            Ok(d) => (d.as_secs() / 86_400) as i64,
            Err(_) => -1,
        }
    }
}

/// Every profile Xcode and the developer portal download put on this Mac.
pub fn installed_profiles() -> Vec<Profile> {
    let Some(home) = tools::home() else { return Vec::new() };
    let dirs = [
        home.join("Library/MobileDevice/Provisioning Profiles"),
        home.join("Library/Developer/Xcode/UserData/Provisioning Profiles"),
    ];
    dirs.iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "mobileprovision"))
        .filter_map(|p| Profile::decode(&p).ok())
        .collect()
}

/// The App Store profile to sign with: covers the bundle ID, unexpired, and contains the identity's
/// certificate. An exact bundle ID beats a wildcard; then the one that lasts longest.
pub fn app_store_profile<'a>(
    profiles: &'a [Profile],
    team: &str,
    bundle_id: &str,
    identity: &Identity,
) -> Option<&'a Profile> {
    profiles
        .iter()
        .filter(|p| {
            p.is_app_store() && !p.expired() && p.covers(team, bundle_id) && p.cert_sha1s.contains(&identity.sha1)
        })
        .max_by_key(|p| (p.app_id == format!("{team}.{bundle_id}"), p.expires))
}

/// The development profile to put the app on a phone with: allows debugging, lists the phone,
/// covers the bundle ID, holds one of the identities' certificates and lasts at least another day.
/// Returns it with the identity it holds. An exact bundle ID beats a wildcard; then the longest.
pub fn development_profile<'a>(
    profiles: &'a [Profile],
    identities: &'a [Identity],
    team: &str,
    bundle_id: &str,
    udid: &str,
) -> Option<(&'a Identity, &'a Profile)> {
    profiles
        .iter()
        .filter(|p| p.is_development() && p.days_left() >= 1 && p.covers(team, bundle_id))
        .filter(|p| p.devices.iter().any(|d| d.eq_ignore_ascii_case(udid)))
        .filter_map(|p| {
            identities
                .iter()
                .find(|i| i.is_development() && p.cert_sha1s.contains(&i.sha1))
                .map(|i| (i, p))
        })
        .max_by_key(|(_, p)| (p.app_id == format!("{team}.{bundle_id}"), p.expires))
}

/// The profile's entitlements, made concrete for one app the way Xcode signs it: wildcards that
/// only say what the profile allows are dropped, and keychain groups name the app.
pub fn app_entitlements(profile: &Profile, team: &str, bundle_id: &str) -> plist::Dictionary {
    let app = format!("{team}.{bundle_id}");
    let wildcard = |v: &plist::Value| match v {
        plist::Value::String(s) => s.contains('*'),
        plist::Value::Array(a) => !a.is_empty() && a.iter().all(|x| x.as_string().is_some_and(|s| s.contains('*'))),
        _ => false,
    };
    let mut out = plist::Dictionary::new();
    for (key, value) in profile.entitlements.iter() {
        match key.as_str() {
            "application-identifier" => {
                out.insert(key.clone(), plist::Value::String(app.clone()));
            }
            "keychain-access-groups" => {
                out.insert(
                    key.clone(),
                    plist::Value::Array(vec![plist::Value::String(app.clone())]),
                );
            }
            _ if wildcard(value) => {}
            _ => {
                out.insert(key.clone(), value.clone());
            }
        }
    }
    out
}

/// `base` with the app's own entitlements on top, where the profile allows them: a key the profile
/// lists, with a value it covers (its `*`, a subset of its array, or the same value). The profile
/// only lists what a build may use, as `*` for associated domains, so an app that needs concrete
/// values, such as `applinks:example.com`, names them in an entitlements file.
pub fn with_app_entitlements(
    mut base: plist::Dictionary,
    profile: &Profile,
    wanted: &plist::Dictionary,
) -> Result<plist::Dictionary> {
    let wild = |v: &plist::Value| v.as_string().is_some_and(|s| s.contains('*'));
    for (key, value) in wanted.iter() {
        // Push follows the profile: development for dev builds, production for the App Store.
        if key == "aps-environment" {
            continue;
        }
        let Some(allowed) = profile.entitlements.get(key) else {
            bail!(
                "the provisioning profile \"{}\" doesn't allow {key}. Turn on its capability for the App ID at developer.apple.com → Identifiers, then make a new profile",
                profile.name
            );
        };
        let covered = match (allowed, value) {
            (a, _) if wild(a) => true,
            (plist::Value::Array(a), _) if a.iter().any(wild) => true,
            (plist::Value::Array(a), plist::Value::Array(v)) => v.iter().all(|x| a.contains(x)),
            (plist::Value::Array(a), v) => a.contains(v),
            (a, v) => a == v,
        };
        if !covered {
            bail!(
                "the provisioning profile \"{}\" doesn't allow {key} = {value:?}, only {allowed:?}",
                profile.name
            );
        }
        base.insert(key.clone(), value.clone());
    }
    Ok(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_find_identity_output() {
        let text = "  1) 0123456789ABCDEF0123456789ABCDEF01234567 \"Apple Distribution: Jane Doe (ABCDE12345)\"\n  2) 89ABCDEF0123456789ABCDEF0123456789ABCDEF \"Apple Development: Jane Doe (XYZ)\"\n     2 valid identities found\n";
        let ids = parse_identities(text);
        assert_eq!(ids.len(), 2);
        assert!(ids[0].is_distribution());
        assert_eq!(ids[0].team(), Some("ABCDE12345"));
        assert!(!ids[1].is_distribution());
    }

    fn profile_xml(devices: bool, debuggable: bool, app_id: &str) -> String {
        let devices = if devices {
            "<key>ProvisionedDevices</key><array><string>0001</string></array>"
        } else {
            ""
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>
<key>Name</key><string>Test</string>
<key>ExpirationDate</key><date>2099-01-01T00:00:00Z</date>
<key>DeveloperCertificates</key><array><data>aGVsbG8=</data></array>
{devices}
<key>Entitlements</key><dict><key>application-identifier</key><string>{app_id}</string><key>get-task-allow</key><{debuggable}/></dict>
</dict></plist>"#
        )
    }

    #[test]
    fn tells_app_store_profiles_apart_and_matches_certificates() {
        let store = Profile::from_plist(
            Path::new("a"),
            profile_xml(false, false, "ABCDE12345.com.example.app").as_bytes(),
        )
        .unwrap();
        assert!(store.is_app_store());
        assert!(store.covers("ABCDE12345", "com.example.app"));
        assert!(!store.covers("ABCDE12345", "com.example.other"));
        assert!(!store.expired());
        // sha1("hello")
        assert_eq!(store.cert_sha1s, vec!["AAF4C61DDCC5E8A2DABEDE0F3B482CD9AEA9434D"]);
        let dev = Profile::from_plist(
            Path::new("b"),
            profile_xml(true, true, "ABCDE12345.com.example.app").as_bytes(),
        )
        .unwrap();
        assert!(!dev.is_app_store());
        let wild = Profile::from_plist(Path::new("c"), profile_xml(false, false, "ABCDE12345.*").as_bytes()).unwrap();
        assert!(wild.covers("ABCDE12345", "com.example.app"));

        let id = Identity {
            sha1: "AAF4C61DDCC5E8A2DABEDE0F3B482CD9AEA9434D".into(),
            name: "Apple Distribution: J (ABCDE12345)".into(),
        };
        let profiles = vec![wild, store.clone(), dev];
        let chosen = app_store_profile(&profiles, "ABCDE12345", "com.example.app", &id).unwrap();
        assert_eq!(chosen.path, Path::new("a"), "the exact bundle ID beats the wildcard");
        let other = Identity {
            sha1: "0".repeat(40),
            ..id
        };
        assert!(app_store_profile(&profiles, "ABCDE12345", "com.example.app", &other).is_none());
    }

    #[test]
    fn picks_the_development_profile_that_lists_the_phone() {
        let hello = "AAF4C61DDCC5E8A2DABEDE0F3B482CD9AEA9434D";
        let dev_id = Identity {
            sha1: hello.into(),
            name: "Apple Development: J (PERSONAL1)".into(),
        };
        let load = |name: &str, xml: String| Profile::from_plist(Path::new(name), xml.as_bytes()).unwrap();
        let dev = load("dev", profile_xml(true, true, "ABCDE12345.com.example.app"));
        let store = load("store", profile_xml(false, false, "ABCDE12345.com.example.app"));
        let old = load(
            "old",
            profile_xml(true, true, "ABCDE12345.com.example.app").replace("2099-01-01", "2001-01-01"),
        );
        let ids = vec![dev_id.clone()];
        let all = vec![store.clone(), old.clone(), dev.clone()];

        let (i, p) = development_profile(&all, &ids, "ABCDE12345", "com.example.app", "0001").unwrap();
        assert_eq!((i.sha1.as_str(), p.path.as_path()), (hello, Path::new("dev")));
        assert!(
            development_profile(&all, &ids, "ABCDE12345", "com.example.app", "0002").is_none(),
            "another phone"
        );
        assert!(
            development_profile(&[store, old], &ids, "ABCDE12345", "com.example.app", "0001").is_none(),
            "App Store and expired profiles don't count"
        );
        let other = vec![Identity {
            sha1: "0".repeat(40),
            ..dev_id.clone()
        }];
        assert!(
            development_profile(&all, &other, "ABCDE12345", "com.example.app", "0001").is_none(),
            "no identity with the profile's certificate"
        );
        let distribution = vec![Identity {
            name: "Apple Distribution: J (ABCDE12345)".into(),
            ..dev_id
        }];
        assert!(development_profile(&all, &distribution, "ABCDE12345", "com.example.app", "0001").is_none());
    }

    #[test]
    fn makes_wildcard_entitlements_concrete() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>
<key>Entitlements</key><dict>
<key>application-identifier</key><string>T.*</string>
<key>keychain-access-groups</key><array><string>T.*</string></array>
<key>com.apple.developer.associated-domains</key><string>*</string>
<key>aps-environment</key><string>development</string>
<key>get-task-allow</key><true/>
</dict></dict></plist>"#;
        let p = Profile::from_plist(Path::new("x"), xml.as_bytes()).unwrap();
        let e = app_entitlements(&p, "T", "com.example.app");
        assert_eq!(
            e.get("application-identifier").and_then(|v| v.as_string()),
            Some("T.com.example.app")
        );
        assert_eq!(
            e.get("keychain-access-groups")
                .and_then(|v| v.as_array())
                .map(|a| a.len()),
            Some(1)
        );
        assert!(!e.contains_key("com.apple.developer.associated-domains"));
        assert_eq!(
            e.get("aps-environment").and_then(|v| v.as_string()),
            Some("development")
        );
        assert_eq!(e.get("get-task-allow").and_then(|v| v.as_boolean()), Some(true));
    }

    #[test]
    fn app_entitlements_fill_in_what_the_profile_allows() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>
<key>Entitlements</key><dict>
<key>application-identifier</key><string>T.com.example.app</string>
<key>com.apple.developer.associated-domains</key><string>*</string>
<key>com.apple.developer.nfc.readersession.formats</key><array><string>NDEF</string><string>TAG</string></array>
<key>aps-environment</key><string>development</string>
</dict></dict></plist>"#;
        let p = Profile::from_plist(Path::new("x"), xml.as_bytes()).unwrap();
        let base = app_entitlements(&p, "T", "com.example.app");
        let array =
            |items: &[&str]| plist::Value::Array(items.iter().map(|s| plist::Value::String(s.to_string())).collect());
        let mut wanted = plist::Dictionary::new();
        wanted.insert(
            "com.apple.developer.associated-domains".into(),
            array(&["applinks:example.com"]),
        );
        wanted.insert("com.apple.developer.nfc.readersession.formats".into(), array(&["TAG"]));
        let e = with_app_entitlements(base.clone(), &p, &wanted).unwrap();
        assert_eq!(
            e.get("com.apple.developer.associated-domains"),
            Some(&array(&["applinks:example.com"]))
        );
        // The app's subset replaces the profile's NDEF and TAG, which App Store Connect rejects.
        assert_eq!(
            e.get("com.apple.developer.nfc.readersession.formats"),
            Some(&array(&["TAG"]))
        );
        assert_eq!(
            e.get("aps-environment").and_then(|v| v.as_string()),
            Some("development")
        );

        // Push stays as the profile says, and one value of the profile's list is allowed.
        let mut push = plist::Dictionary::new();
        push.insert("aps-environment".into(), plist::Value::String("production".into()));
        push.insert(
            "com.apple.developer.nfc.readersession.formats".into(),
            plist::Value::String("TAG".into()),
        );
        let e = with_app_entitlements(base.clone(), &p, &push).unwrap();
        assert_eq!(
            e.get("aps-environment").and_then(|v| v.as_string()),
            Some("development")
        );

        let mut more = plist::Dictionary::new();
        more.insert("com.apple.developer.nfc.readersession.formats".into(), array(&["PACE"]));
        assert!(with_app_entitlements(base.clone(), &p, &more).is_err());
        let mut missing = plist::Dictionary::new();
        missing.insert("com.apple.developer.healthkit".into(), plist::Value::Boolean(true));
        assert!(with_app_entitlements(base, &p, &missing).is_err());
    }
}
