//! The Google Play Developer API: a service account token, then the edit flow every release goes
//! through (insert an edit, upload the bundle, set the track, commit).

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::json;

const API: &str = "https://androidpublisher.googleapis.com/androidpublisher/v3/applications";
const UPLOAD: &str = "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications";
const SCOPE: &str = "https://www.googleapis.com/auth/androidpublisher";

#[derive(Deserialize)]
pub struct ServiceAccount {
    #[serde(rename = "type")]
    pub kind: String,
    pub client_email: String,
    pub private_key: String,
    pub token_uri: String,
}

impl ServiceAccount {
    pub fn read(path: &Path) -> Result<ServiceAccount> {
        let text = std::fs::read_to_string(path).with_context(|| format!("couldn't read {}", path.display()))?;
        let account: ServiceAccount = serde_json::from_str(&text).context("not a Google service account key (JSON)")?;
        if account.kind != "service_account" {
            bail!(
                "{} is a `{}` key, not a service account key",
                path.display(),
                account.kind
            );
        }
        Ok(account)
    }
}

#[derive(Serialize)]
struct Claims<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: u64,
    exp: u64,
}

/// An OAuth access token for the Play Developer API, from the service account's own key.
pub fn token(account: &ServiceAccount) -> Result<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let claims = Claims {
        iss: &account.client_email,
        scope: SCOPE,
        aud: &account.token_uri,
        iat: now,
        exp: now + 3600,
    };
    let key = jsonwebtoken::EncodingKey::from_rsa_pem(account.private_key.as_bytes())
        .context("the service account's private_key isn't an RSA key")?;
    let assertion = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256),
        &claims,
        &key,
    )?;
    let response = ureq::post(&account.token_uri).send_form(&[
        ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
        ("assertion", &assertion),
    ]);
    let v: serde_json::Value = match response {
        Ok(r) => r.into_json()?,
        Err(ureq::Error::Status(code, r)) => bail!(
            "Google refused the service account ({code}): {}",
            r.into_string().unwrap_or_default()
        ),
        Err(e) => return Err(e).context("couldn't reach Google's token endpoint"),
    };
    v["access_token"]
        .as_str()
        .map(str::to_string)
        .context("Google's token answer had no access_token")
}

/// Turns a Play API error into one line, with a hint for the mistakes people make first.
/// Google's front end answers some errors with an HTML page; keep only its one-line message.
fn plain_text(body: &str) -> String {
    let body = body.trim();
    if !body.starts_with('<') {
        return body.to_string();
    }
    let mut text = String::new();
    let mut in_tag = false;
    for c in body.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' ');
            }
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    // The page's last sentence is the message; its <style> text comes first.
    let words: Vec<&str> = text.split_whitespace().collect();
    let joined = words.join(" ");
    joined
        .rsplit("That’s an error.")
        .next()
        .unwrap_or(&joined)
        .replace("That’s all we know.", "")
        .trim()
        .to_string()
}

/// Sends a file as the body, reporting progress as it goes. Content-Length is set by hand: a
/// reader body would otherwise go chunked, and Google wants a length.
fn send_file(request: ureq::Request, path: &Path) -> Result<std::result::Result<ureq::Response, ureq::Error>> {
    struct Counted {
        file: std::fs::File,
        sent: u64,
        total: u64,
    }
    impl std::io::Read for Counted {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.file.read(buf)?;
            self.sent += n as u64;
            crate::term::progress(self.sent, self.total);
            Ok(n)
        }
    }
    let total = std::fs::metadata(path)?.len();
    let body = Counted {
        file: std::fs::File::open(path)?,
        sent: 0,
        total,
    };
    Ok(request.set("Content-Length", &total.to_string()).send(body))
}

fn api_error(code: u16, body: &str) -> anyhow::Error {
    let message = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["error"]["message"].as_str().map(str::to_string))
        .unwrap_or_else(|| plain_text(body));
    let lower = message.to_lowercase();
    let hint = if lower.contains("draft app") {
        "\n  Hint: Play still treats this app as a draft. Pass --release-status draft, then roll the release out in Play Console."
    } else if code == 403 || lower.contains("permission") {
        "\n  Hint: in Play Console → Users and permissions, invite the service account's email and give it release permissions for this app."
    } else if lower.contains("version code") && lower.contains("already") {
        "\n  Hint: that versionCode is taken; pass a higher --version-code, or leave it on auto."
    } else if code == 404 {
        "\n  Hint: check application-id; the app must already exist in Play Console, with one bundle uploaded by hand."
    } else {
        ""
    };
    anyhow::anyhow!("Google Play answered {code}: {message}{hint}")
}

fn call(request: ureq::Request, body: Option<serde_json::Value>) -> Result<serde_json::Value> {
    let result = match body {
        Some(b) => request.send_json(b),
        // Google answers 411 to a POST without Content-Length, which a bodyless call() leaves out.
        None if matches!(request.method(), "POST" | "PUT") => request.send_bytes(&[]),
        None => request.call(),
    };
    match result {
        Ok(r) => {
            let text = r.into_string()?;
            Ok(if text.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(&text)?
            })
        }
        Err(ureq::Error::Status(code, r)) => Err(api_error(code, &r.into_string().unwrap_or_default())),
        Err(e) => Err(e).context("couldn't reach Google Play"),
    }
}

pub struct Client {
    token: String,
    package: String,
}

pub struct Edit<'a> {
    client: &'a Client,
    pub id: String,
}

impl Client {
    pub fn new(account: &ServiceAccount, package: &str) -> Result<Client> {
        Ok(Client {
            token: token(account)?,
            package: package.to_string(),
        })
    }

    fn auth(&self, request: ureq::Request) -> ureq::Request {
        request.set("Authorization", &format!("Bearer {}", self.token))
    }

    pub fn insert_edit(&self) -> Result<Edit<'_>> {
        let v = call(
            self.auth(ureq::post(&format!("{API}/{}/edits", self.package))),
            Some(json!({})),
        )?;
        let id = v["id"].as_str().context("Play's edit had no id")?.to_string();
        Ok(Edit { client: self, id })
    }
}

impl Edit<'_> {
    fn url(&self, rest: &str) -> String {
        format!("{API}/{}/edits/{}{rest}", self.client.package, self.id)
    }

    /// Every versionCode on every track, for `--version-code auto`.
    pub fn highest_version_code(&self) -> Result<Option<u64>> {
        let v = call(self.client.auth(ureq::get(&self.url("/tracks"))), None)?;
        Ok(highest_version_code(&v))
    }

    pub fn upload_bundle(&self, aab: &Path) -> Result<u64> {
        let url = format!(
            "{UPLOAD}/{}/edits/{}/bundles?uploadType=media",
            self.client.package, self.id
        );
        let request = self
            .client
            .auth(ureq::post(&url))
            .set("Content-Type", "application/octet-stream");
        let v: serde_json::Value = match send_file(request, aab)? {
            Ok(r) => r.into_json()?,
            Err(ureq::Error::Status(code, r)) => return Err(api_error(code, &r.into_string().unwrap_or_default())),
            Err(e) => return Err(e).context("couldn't upload the bundle"),
        };
        v["versionCode"]
            .as_u64()
            .context("Play didn't say which versionCode it received")
    }

    pub fn set_track(&self, track: &str, release: &serde_json::Value) -> Result<()> {
        call(
            self.client.auth(ureq::put(&self.url(&format!("/tracks/{track}")))),
            Some(json!({ "track": track, "releases": [release] })),
        )?;
        Ok(())
    }

    pub fn commit(&self, changes_not_sent_for_review: bool) -> Result<()> {
        let mut url = self.url(":commit");
        if changes_not_sent_for_review {
            url.push_str("?changesNotSentForReview=true");
        }
        call(self.client.auth(ureq::post(&url)), None)?;
        Ok(())
    }

    /// Throws the edit away, so a failed submit leaves nothing half-done in Play Console.
    pub fn delete(self) {
        let _ = call(self.client.auth(ureq::delete(&self.url(""))), None);
    }
}

fn highest_version_code(v: &serde_json::Value) -> Option<u64> {
    v["tracks"]
        .as_array()?
        .iter()
        .flat_map(|t| t["releases"].as_array().into_iter().flatten())
        .flat_map(|r| r["versionCodes"].as_array().into_iter().flatten())
        .filter_map(|c| c.as_str().and_then(|s| s.parse().ok()).or_else(|| c.as_u64()))
        .max()
}

/// The release a track update carries.
pub fn release(
    version_code: u64,
    name: &str,
    status: &str,
    rollout: Option<f64>,
    notes: Option<&str>,
) -> serde_json::Value {
    let mut r = json!({ "versionCodes": [version_code.to_string()], "status": status, "name": name });
    if let Some(fraction) = rollout {
        r["userFraction"] = json!(fraction);
    }
    if let Some(text) = notes {
        r["releaseNotes"] = json!([{ "language": "en-US", "text": text }]);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uploads_send_a_length_not_chunks() {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut headers = Vec::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                headers.push(line.trim().to_lowercase());
            }
            let mut body = vec![0u8; 5000];
            reader.read_exact(&mut body).unwrap();
            let mut stream = stream;
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}")
                .unwrap();
            (headers, body)
        });
        let dir = std::env::temp_dir().join(format!("hyuskui-upload-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app.aab");
        std::fs::write(&file, vec![7u8; 5000]).unwrap();
        let response = send_file(ureq::post(&format!("http://127.0.0.1:{port}/upload")), &file).unwrap();
        assert!(response.is_ok());
        let (headers, body) = server.join().unwrap();
        assert!(headers.contains(&"content-length: 5000".to_string()), "{headers:?}");
        assert!(
            !headers.iter().any(|h| h.starts_with("transfer-encoding")),
            "{headers:?}"
        );
        assert_eq!(body, vec![7u8; 5000]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn finds_the_highest_version_code_on_any_track() {
        let v = json!({"tracks": [
            {"track": "internal", "releases": [{"versionCodes": ["1"]}, {"versionCodes": ["4", "3"]}]},
            {"track": "production", "releases": []},
            {"track": "beta"}
        ]});
        assert_eq!(highest_version_code(&v), Some(4));
        assert_eq!(highest_version_code(&json!({"tracks": []})), None);
    }

    #[test]
    fn builds_a_staged_release_with_notes() {
        let r = release(5, "0.2.0 (5)", "inProgress", Some(0.1), Some("Fixes"));
        assert_eq!(r["versionCodes"][0], "5");
        assert_eq!(r["userFraction"], 0.1);
        assert_eq!(r["releaseNotes"][0]["language"], "en-US");
        let plain = release(5, "x", "completed", None, None);
        assert!(plain.get("userFraction").is_none());
    }

    #[test]
    fn boils_an_html_error_page_down_to_its_message() {
        let page = "<!DOCTYPE html><html><style>*{margin:0}</style><p><b>411.</b> <ins>That’s an error.</ins><p>POST requests require a <code>Content-length</code> header.  <ins>That’s all we know.</ins>";
        assert_eq!(plain_text(page), "POST requests require a Content-length header.");
        assert_eq!(plain_text(" plain "), "plain");
    }

    #[test]
    fn explains_the_draft_app_error() {
        let e = api_error(
            400,
            r#"{"error":{"message":"Only releases with status draft may be created on draft app."}}"#,
        );
        assert!(e.to_string().contains("--release-status draft"));
        let e = api_error(403, r#"{"error":{"message":"The caller does not have permission"}}"#);
        assert!(e.to_string().contains("Users and permissions"));
    }
}
