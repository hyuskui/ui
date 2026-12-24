//! The App Store Connect API, read-only in phase 1: the app record for a bundle ID and the last
//! build number. Uploads go through Apple's `altool` (see `ios.rs`).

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
    match ureq::get(url).set("Authorization", &format!("Bearer {token}")).call() {
        Ok(response) => Ok(response.into_json()?),
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            let detail = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v["errors"][0]["detail"].as_str().map(str::to_string))
                .unwrap_or(body);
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
