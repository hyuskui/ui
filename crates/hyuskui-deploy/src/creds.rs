//! Keys and passwords. They never live in the repo: each value comes from an environment variable,
//! or else from an env file in `~/.config/hyuskui/` (`asc.env`, `android.env`). Values are never
//! printed; passwords reach jarsigner and keytool through a child's environment or a file, never
//! its arguments.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::tools;

/// Reads `KEY=value` lines, with or without `export`, quotes and `#` comments. Nothing is run.
pub fn parse_env_file(text: &str) -> BTreeMap<String, String> {
    let mut vars = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
            .unwrap_or(value);
        vars.insert(key.trim().to_string(), value.to_string());
    }
    vars
}

/// Where keys and env files live: HYUSKUI_CONFIG_DIR, else ~/.config/hyuskui. Only an absolute
/// path counts, so credentials are never read from the directory deploy happens to run in.
pub fn config_dir() -> Option<PathBuf> {
    match std::env::var_os("HYUSKUI_CONFIG_DIR") {
        Some(dir) => Some(PathBuf::from(dir)).filter(|p| p.is_absolute()),
        None => tools::home().map(|h| h.join(".config/hyuskui")),
    }
}

/// The config directory for messages, even when there isn't a usable one.
pub fn config_dir_shown() -> PathBuf {
    config_dir().unwrap_or_else(|| PathBuf::from("~/.config/hyuskui (set HOME, or an absolute HYUSKUI_CONFIG_DIR)"))
}

/// One env file's values, with real environment variables taking precedence.
pub struct Source {
    file: PathBuf,
    vars: BTreeMap<String, String>,
}

impl Source {
    pub fn load(name: &str) -> Source {
        let vars = config_dir()
            .and_then(|dir| std::fs::read_to_string(dir.join(name)).ok())
            .map(|t| parse_env_file(&t))
            .unwrap_or_default();
        let file = config_dir_shown().join(name);
        Source { file, vars }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        std::env::var(key)
            .ok()
            .or_else(|| self.vars.get(key).cloned())
            .filter(|v| !v.is_empty())
    }

    pub fn path(&self, key: &str) -> Option<PathBuf> {
        self.get(key).and_then(|v| tools::expand(&v))
    }

    pub fn file(&self) -> &Path {
        &self.file
    }
}

/// An App Store Connect API key: Users and Access → Integrations → App Store Connect API.
pub struct AscKey {
    pub key_path: PathBuf,
    pub key_id: String,
    pub issuer_id: String,
}

pub struct Apple {
    pub key: Option<AscKey>,
    /// What's missing, for doctor and for the error before an upload.
    pub missing: Vec<&'static str>,
    pub team_id: Option<String>,
    pub asc_app_id: Option<String>,
    pub file: PathBuf,
}

pub fn apple() -> Apple {
    let src = Source::load("asc.env");
    let key_path = src.path("ASC_API_KEY_PATH");
    let key_id = src.get("ASC_API_KEY_ID");
    let issuer_id = src.get("ASC_API_KEY_ISSUER_ID");
    let mut missing = Vec::new();
    if key_path.is_none() {
        missing.push("ASC_API_KEY_PATH");
    }
    if key_id.is_none() {
        missing.push("ASC_API_KEY_ID");
    }
    if issuer_id.is_none() {
        missing.push("ASC_API_KEY_ISSUER_ID");
    }
    let key = match (key_path, key_id, issuer_id) {
        (Some(key_path), Some(key_id), Some(issuer_id)) => Some(AscKey {
            key_path,
            key_id,
            issuer_id,
        }),
        _ => None,
    };
    Apple {
        key,
        missing,
        team_id: src.get("APPLE_TEAM_ID"),
        asc_app_id: src.get("ASC_APP_ID"),
        file: src.file().to_path_buf(),
    }
}

/// A password given directly or as a file holding it.
pub enum Secret {
    Value(String),
    File(PathBuf),
}

impl Secret {
    /// The `-storepass:env NAME` / `-storepass:file PATH` form keytool and jarsigner take, and the
    /// environment the child needs for the `:env` form.
    pub fn jdk_arg(&self, flag: &str, env_name: &str) -> (Vec<String>, Option<(String, String)>) {
        match self {
            Secret::Value(v) => (
                vec![format!("{flag}:env"), env_name.to_string()],
                Some((env_name.to_string(), v.clone())),
            ),
            Secret::File(p) => (vec![format!("{flag}:file"), p.display().to_string()], None),
        }
    }
}

pub struct Keystore {
    pub path: PathBuf,
    pub alias: String,
    pub store_password: Secret,
    pub key_password: Secret,
}

pub struct Google {
    pub service_account: Option<PathBuf>,
    pub keystore: Option<Keystore>,
    pub missing: Vec<&'static str>,
    pub file: PathBuf,
}

pub fn google() -> Google {
    let src = Source::load("android.env");
    let mut missing = Vec::new();
    let service_account = src.path("GOOGLE_SERVICE_ACCOUNT_KEY_PATH").or_else(|| {
        let default = config_dir()?.join("play-service-account.json");
        default.exists().then_some(default)
    });
    if service_account.is_none() {
        missing.push("GOOGLE_SERVICE_ACCOUNT_KEY_PATH");
    }
    let secret = |value: &str, file: &str| {
        src.get(value)
            .map(Secret::Value)
            .or_else(|| src.path(file).map(Secret::File))
    };
    let path = src.path("ANDROID_KEYSTORE");
    let alias = src.get("ANDROID_KEY_ALIAS");
    let store_password = secret("ANDROID_KEYSTORE_PASSWORD", "ANDROID_KEYSTORE_PASSWORD_FILE");
    if path.is_none() {
        missing.push("ANDROID_KEYSTORE");
    }
    if alias.is_none() {
        missing.push("ANDROID_KEY_ALIAS");
    }
    if store_password.is_none() {
        missing.push("ANDROID_KEYSTORE_PASSWORD or ANDROID_KEYSTORE_PASSWORD_FILE");
    }
    let keystore = match (path, alias, store_password) {
        (Some(path), Some(alias), Some(store_password)) => {
            // Most upload keys use the keystore's password; a separate one is optional.
            let key_password =
                secret("ANDROID_KEY_PASSWORD", "ANDROID_KEY_PASSWORD_FILE").unwrap_or(match &store_password {
                    Secret::Value(v) => Secret::Value(v.clone()),
                    Secret::File(p) => Secret::File(p.clone()),
                });
            Some(Keystore {
                path,
                alias,
                store_password,
                key_password,
            })
        }
        _ => None,
    };
    Google {
        service_account,
        keystore,
        missing,
        file: src.file().to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_env_files_people_write() {
        let vars = parse_env_file(
            "# a comment\nexport ASC_API_KEY_ID=ABC123\nASC_API_KEY_PATH=\"$HOME/.config/hyuskui/AuthKey_ABC123.p8\"\nEMPTY=\nQ='single'\nnot a line\n",
        );
        assert_eq!(vars["ASC_API_KEY_ID"], "ABC123");
        assert_eq!(vars["ASC_API_KEY_PATH"], "$HOME/.config/hyuskui/AuthKey_ABC123.p8");
        assert_eq!(vars["Q"], "single");
        assert_eq!(vars["EMPTY"], "");
        assert!(!vars.contains_key("not a line"));
    }

    #[test]
    fn a_password_goes_through_env_or_file_never_argv() {
        let (args, env) = Secret::Value("hunter2".into()).jdk_arg("-storepass", "HYUSKUI_STOREPASS");
        assert_eq!(args, vec!["-storepass:env", "HYUSKUI_STOREPASS"]);
        assert!(!args.iter().any(|a| a.contains("hunter2")));
        assert_eq!(env, Some(("HYUSKUI_STOREPASS".into(), "hunter2".into())));
        let (args, env) = Secret::File("/k/.storepass".into()).jdk_arg("-keypass", "X");
        assert_eq!(args, vec!["-keypass:file", "/k/.storepass"]);
        assert!(env.is_none());
    }
}
