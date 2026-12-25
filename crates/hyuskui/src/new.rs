//! `cargo hyuskui new <name>`: a new app for iPhone and Android from the template in
//! /templates/app, embedded in the binary so it works offline. The template's placeholders are
//! `myapp` (the crate, binary and library), `com.example.myapp` (the bundle and application ID)
//! and `My App` (the name under the icon).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

include!(concat!(env!("OUT_DIR"), "/template.rs"));

pub struct Options {
    pub id: Option<String>,
    pub display_name: Option<String>,
}

/// What replaces the placeholders.
#[derive(Debug, PartialEq)]
pub struct Names {
    /// The crate, binary and library name: lowercase, digits and underscores.
    pub krate: String,
    pub id: String,
    pub display: String,
}

pub fn names(name: &str, options: &Options) -> Result<Names> {
    let krate = name.replace('-', "_");
    let valid = krate.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && krate
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !valid {
        bail!(
            "the app name must start with a lowercase letter and use only lowercase letters, digits, - and _, like `my-app`"
        );
    }
    let id = match &options.id {
        Some(id) => id.clone(),
        None => format!("com.example.{}", krate.replace('_', "")),
    };
    // Android application IDs are stricter than Apple bundle IDs, so one rule covers both.
    let segments: Vec<&str> = id.split('.').collect();
    if segments.len() < 2
        || !segments.iter().all(|s| {
            s.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    {
        bail!(
            "--id must look like `com.yourcompany.app`: two or more parts, each starting with a letter, with letters, digits and _"
        );
    }
    let display = options.display_name.clone().unwrap_or_else(|| {
        name.split(['-', '_'])
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    });
    if display.contains(['<', '>', '&', '"']) {
        bail!("the display name can't contain < > & or \"");
    }
    Ok(Names { krate, id, display })
}

/// The template file with the placeholders replaced; binary files pass through.
pub fn fill(content: &[u8], names: &Names) -> Vec<u8> {
    match std::str::from_utf8(content) {
        Ok(text) => fill_text(text, names).into_bytes(),
        Err(_) => content.to_vec(),
    }
}

/// One pass, longest placeholder first, so a value that itself contains `myapp` (the default ID
/// of an app named my-app, say) is never rewritten again.
fn fill_text(text: &str, names: &Names) -> String {
    let placeholders = [
        ("com.example.myapp", names.id.as_str()),
        ("My App", names.display.as_str()),
        ("myapp", names.krate.as_str()),
    ];
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    'scan: while !rest.is_empty() {
        for (placeholder, value) in placeholders {
            if let Some(after) = rest.strip_prefix(placeholder) {
                out.push_str(value);
                rest = after;
                continue 'scan;
            }
        }
        let next = rest.chars().next().unwrap();
        out.push(next);
        rest = &rest[next.len_utf8()..];
    }
    out
}

pub fn run(name: &str, options: &Options) -> Result<()> {
    let names = names(name, options)?;
    let dir = PathBuf::from(name);
    if dir.exists() {
        bail!("{} already exists", dir.display());
    }
    write(&dir, &names)?;
    // Short lines: the first fits an 80-column terminal whatever the name.
    println!("Created {name} for iPhone and Android.");
    println!("  {} · {}", names.display, names.id);
    println!();
    println!("  cd {name}");
    println!("  cargo hyuskui dev      # i: iOS Simulator, p: iPhone, a: Android");
    println!();
    println!("dev needs the deploy crate once: cargo install hyuskui-deploy");
    println!("Without it, ./run-ios.sh and ./run-android.sh build and launch the app. README.md has the rest.");
    Ok(())
}

fn write(dir: &Path, names: &Names) -> Result<()> {
    for (rel, content) in TEMPLATE {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, fill(content, names)).with_context(|| format!("couldn't write {}", path.display()))?;
        #[cfg(unix)]
        if rel.ends_with(".sh") || rel.ends_with("gradlew") {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(id: Option<&str>) -> Options {
        Options {
            id: id.map(str::to_string),
            display_name: None,
        }
    }

    #[test]
    fn derives_names_from_the_app_name() {
        assert_eq!(
            names("field-notes", &opts(None)).unwrap(),
            Names {
                krate: "field_notes".into(),
                id: "com.example.fieldnotes".into(),
                display: "Field Notes".into()
            }
        );
        assert_eq!(names("x", &opts(Some("io.acme.x"))).unwrap().id, "io.acme.x");
        assert!(names("Field", &opts(None)).is_err());
        assert!(names("1app", &opts(None)).is_err());
        assert!(names("app", &opts(Some("acme"))).is_err());
        assert!(names("app", &opts(Some("com.acme-co.app"))).is_err());
    }

    #[test]
    fn fills_every_placeholder_and_leaves_binaries_alone() {
        let n = names("field-notes", &opts(Some("io.acme.notes"))).unwrap();
        let out = String::from_utf8(fill(
            b"name = \"myapp\"\nbundle-id = \"com.example.myapp\"\n<string>My App</string> libmyapp.so",
            &n,
        ))
        .unwrap();
        assert_eq!(
            out,
            "name = \"field_notes\"\nbundle-id = \"io.acme.notes\"\n<string>Field Notes</string> libfield_notes.so"
        );
        // An app named my-app gets the ID com.example.myapp, which holds the crate placeholder.
        let n = names("my-app", &opts(None)).unwrap();
        let out = String::from_utf8(fill(b"bundle-id = \"com.example.myapp\" bin = \"myapp\"", &n)).unwrap();
        assert_eq!(out, "bundle-id = \"com.example.myapp\" bin = \"my_app\"");
        let png = [0x89u8, b'P', b'N', b'G', 0xff, 0xfe];
        assert_eq!(fill(&png, &n), png.to_vec());
    }

    #[test]
    fn the_template_is_embedded_with_no_build_output() {
        let paths: Vec<&str> = TEMPLATE.iter().map(|(p, _)| *p).collect();
        for needed in [
            "Cargo.toml",
            "src/app.rs",
            "src/main.rs",
            "src/lib.rs",
            "ios/Info.plist",
            "android/gradlew",
        ] {
            assert!(paths.contains(&needed), "{needed} missing");
        }
        assert!(
            paths
                .iter()
                .all(|p| !p.contains("jniLibs") && !p.starts_with("target/"))
        );
    }

    /// The template pins what the gallery apps build the components with, so `new` never starts
    /// someone on a GPUI or gpui-mobile the library isn't tested against.
    #[test]
    fn the_template_pins_what_the_gallery_apps_use() {
        let template =
            String::from_utf8(TEMPLATE.iter().find(|(p, _)| *p == "Cargo.toml").unwrap().1.to_vec()).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Ok(android) = std::fs::read_to_string(repo.join("apps/android/Cargo.toml")) else {
            return; // a published crate has no gallery apps next to it
        };
        let pin = |text: &str, key: &str| -> Option<String> {
            text.lines()
                .find(|l| l.trim_start().starts_with(key))
                .map(|l| l.split('=').skip(1).collect::<Vec<_>>().join("=").trim().to_string())
        };
        assert_eq!(
            pin(&template, "gpui = "),
            pin(&android, "gpui = "),
            "gpui differs from apps/android"
        );
        assert_eq!(
            pin(&template, "gpui-mobile = "),
            pin(&android, "gpui-mobile = "),
            "gpui-mobile differs from apps/android"
        );
        // Android hot reload needs the same GPUI fork commit the gallery builds and tests with.
        let fork = |text: &str| text.lines().find(|l| l.starts_with("gpui = { git")).map(str::to_string);
        assert!(fork(&template).is_some(), "the template doesn't patch gpui");
        assert_eq!(
            fork(&template),
            fork(&android),
            "the GPUI fork differs from apps/android"
        );
        let ios = std::fs::read_to_string(repo.join("apps/ios/Cargo.toml")).unwrap();
        let minor = |text: &str| {
            pin(text, "gpui = ").map(|v| {
                v.trim_matches(|c| !char::is_ascii_digit(&c))
                    .split('.')
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(".")
            })
        };
        assert_eq!(
            minor(&template),
            minor(&ios),
            "gpui's minor version differs from apps/ios"
        );
    }
}
