//! The App Store Connect API: the app record for a bundle ID and the last build number for submit,
//! and for `dev` on an iPhone, the team's devices, App IDs and development certificates, plus the
//! one write dev makes: registering a phone and creating a development profile (each asked first).
//! Uploads go through Apple's `altool` (see `ios.rs`).

use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::creds::AscKey;

const API: &str = "https://api.appstoreconnect.apple.com/v1";

#[derive(Serialize)]
struct Claims<'a> {
    iss: &'a str,
    iat: u64,
    exp: u64,
    aud: &'a str,
}

/// A 20-minute token, the longest Apple accepts.
pub fn token(key: &AscKey) -> Result<String> {
    let pem = std::fs::read(&key.key_path).with_context(|| format!("couldn't read {}", key.key_path.display()))?;
    let encoding = jsonwebtoken::EncodingKey::from_ec_pem(&pem)
        .context("the App Store Connect key isn't an EC private key (.p8)")?;
    let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::ES256);
    header.kid = Some(key.key_id.clone());
    header.typ = Some("JWT".into());
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let claims = Claims {
        iss: &key.issuer_id,
        iat: now,
        exp: now + 1200,
        aud: "appstoreconnect-v1",
    };
    Ok(jsonwebtoken::encode(&header, &claims, &encoding)?)
}

fn get(token: &str, url: &str) -> Result<serde_json::Value> {
    answer(ureq::get(url).set("Authorization", &format!("Bearer {token}")).call())
}

fn post(token: &str, url: &str, body: serde_json::Value) -> Result<serde_json::Value> {
    answer(
        ureq::post(url)
            .set("Authorization", &format!("Bearer {token}"))
            .send_json(body),
    )
}

fn answer(result: Result<ureq::Response, ureq::Error>) -> Result<serde_json::Value> {
    match result {
        Ok(response) => Ok(response.into_json()?),
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            let detail = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v["errors"][0]["detail"].as_str().map(str::to_string))
                .unwrap_or(body);
            if code == 403 {
                bail!(
                    "App Store Connect refused the key (403): its role can't do this. Give the key the Admin or App Manager role, or make the profile in Xcode. {detail}"
                );
            }
            if code == 401 {
                bail!(
                    "App Store Connect refused the key (401): check ASC_API_KEY_ID and ASC_API_KEY_ISSUER_ID. {detail}"
                );
            }
            bail!("App Store Connect answered {code}: {detail}")
        }
        Err(e) => Err(e).context("couldn't reach App Store Connect"),
    }
}

pub struct App {
    pub id: String,
    pub name: String,
}

/// The app record for a bundle ID, if the key's team has one.
pub fn find_app(key: &AscKey, bundle_id: &str) -> Result<Option<App>> {
    let t = token(key)?;
    let v = get(
        &t,
        &format!("{API}/apps?filter[bundleId]={bundle_id}&fields[apps]=name,bundleId&limit=2"),
    )?;
    Ok(v["data"]
        .as_array()
        .and_then(|a| a.iter().find(|app| app["attributes"]["bundleId"] == bundle_id))
        .map(|app| App {
            id: app["id"].as_str().unwrap_or_default().to_string(),
            name: app["attributes"]["name"].as_str().unwrap_or_default().to_string(),
        }))
}

/// The highest CFBundleVersion App Store Connect has for the app, across every version.
pub fn last_build_number(key: &AscKey, app_id: &str) -> Result<Option<u64>> {
    let t = token(key)?;
    let v = get(
        &t,
        &format!("{API}/builds?filter[app]={app_id}&fields[builds]=version&sort=-uploadedDate&limit=200"),
    )?;
    Ok(highest_build(&v))
}

pub struct Device {
    pub enabled: bool,
}

/// The team's record of a device, by UDID.
pub fn find_device(token: &str, udid: &str) -> Result<Option<Device>> {
    let v = get(token, &format!("{API}/devices?filter[udid]={udid}&limit=20"))?;
    Ok(v["data"]
        .as_array()
        .and_then(|a| {
            a.iter().find(|d| {
                d["attributes"]["udid"]
                    .as_str()
                    .is_some_and(|u| u.eq_ignore_ascii_case(udid))
            })
        })
        .map(|d| Device {
            enabled: d["attributes"]["status"] == "ENABLED",
        }))
}

/// Adds an iPhone to the team. Apple counts it against the year's 100 iPhones until the
/// membership renews, even if it's disabled sooner.
pub fn register_device(token: &str, udid: &str, name: &str) -> Result<Device> {
    let v = post(
        token,
        &format!("{API}/devices"),
        serde_json::json!({"data": {"type": "devices", "attributes": {"name": name, "udid": udid, "platform": "IOS"}}}),
    )?;
    v["data"]["id"]
        .as_str()
        .context("App Store Connect didn't register the device")?;
    Ok(Device {
        enabled: v["data"]["attributes"]["status"] == "ENABLED",
    })
}

/// Every enabled iOS device of the team, so one profile serves each of them.
pub fn enabled_devices(token: &str) -> Result<Vec<String>> {
    let v = get(
        token,
        &format!("{API}/devices?filter[platform]=IOS&filter[status]=ENABLED&limit=200"),
    )?;
    Ok(ids(&v))
}

/// The App ID (bundle ID record) for exactly this identifier; the filter also matches prefixes.
pub fn find_bundle_id(token: &str, identifier: &str) -> Result<Option<String>> {
    let v = get(
        token,
        &format!("{API}/bundleIds?filter[identifier]={identifier}&limit=200"),
    )?;
    Ok(v["data"].as_array().and_then(|a| {
        a.iter()
            .find(|b| b["attributes"]["identifier"] == identifier)
            .and_then(|b| b["id"].as_str().map(str::to_string))
    }))
}

/// The team's development certificates: (id, SHA-1 of the certificate, upper-case hex).
pub fn development_certificates(token: &str) -> Result<Vec<(String, String)>> {
    use base64::Engine;
    let v = get(
        token,
        &format!("{API}/certificates?filter[certificateType]=DEVELOPMENT,IOS_DEVELOPMENT&limit=200"),
    )?;
    Ok(v["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let der = base64::engine::general_purpose::STANDARD
                .decode(c["attributes"]["certificateContent"].as_str()?)
                .ok()?;
            let sha1 = sha1_smol::Sha1::from(der).digest().to_string().to_uppercase();
            Some((c["id"].as_str()?.to_string(), sha1))
        })
        .collect())
}

/// Creates an iOS development profile and returns the `.mobileprovision` bytes.
pub fn create_development_profile(
    token: &str,
    name: &str,
    bundle_id_record: &str,
    certificate: &str,
    devices: &[String],
) -> Result<Vec<u8>> {
    use base64::Engine;
    let devices: Vec<serde_json::Value> = devices
        .iter()
        .map(|id| serde_json::json!({"type": "devices", "id": id}))
        .collect();
    let v = post(
        token,
        &format!("{API}/profiles"),
        serde_json::json!({"data": {
            "type": "profiles",
            "attributes": {"name": name, "profileType": "IOS_APP_DEVELOPMENT"},
            "relationships": {
                "bundleId": {"data": {"type": "bundleIds", "id": bundle_id_record}},
                "certificates": {"data": [{"type": "certificates", "id": certificate}]},
                "devices": {"data": devices}
            }
        }}),
    )?;
    let content = v["data"]["attributes"]["profileContent"]
        .as_str()
        .context("App Store Connect returned no profile content")?;
    Ok(base64::engine::general_purpose::STANDARD.decode(content)?)
}

fn ids(v: &serde_json::Value) -> Vec<String> {
    v["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d["id"].as_str().map(str::to_string))
        .collect()
}

fn highest_build(v: &serde_json::Value) -> Option<u64> {
    v["data"]
        .as_array()?
        .iter()
        .filter_map(|b| b["attributes"]["version"].as_str()?.parse::<u64>().ok())
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_highest_numeric_build() {
        let v = serde_json::json!({"data": [
            {"attributes": {"version": "7"}},
            {"attributes": {"version": "12"}},
            {"attributes": {"version": "1.2.3"}}
        ]});
        assert_eq!(highest_build(&v), Some(12));
        assert_eq!(highest_build(&serde_json::json!({"data": []})), None);
    }
}
