//! Mounts /registry as `crate::theme`, `crate::icons`, `crate::ui::*` and `crate::examples::*`, the same
//! module paths `cargo hyuskui add` produces, and builds a router from component name to demo.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // dev.sh builds from a copy inside this crate, the only place `dx` watches for changes.
    println!("cargo:rerun-if-env-changed=HYUSKUI_REGISTRY");
    let registry = env::var_os("HYUSKUI_REGISTRY")
        .map_or_else(|| manifest_dir.join("../../registry"), PathBuf::from)
        .canonicalize()
        .expect("registry/ not found");
    // A directory's mtime changes when files are added or removed, but cargo only checks
    // the paths it is told about, so name each directory and file.
    let variant_dirs = subdirs(&registry.join("examples"));
    for dir in [
        registry.clone(),
        registry.join("ui"),
        registry.join("ios"),
        registry.join("android"),
        registry.join("examples"),
    ]
    .into_iter()
    .chain(variant_dirs.iter().map(|(_, d)| d.clone()))
    {
        println!("cargo:rerun-if-changed={}", dir.display());
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            println!("cargo:rerun-if-changed={}", entry.path().display());
        }
    }

    // registry/ios/storekit.rs, qr_scanner.rs, keychain.rs, push.rs and the device APIs call
    // Apple frameworks through Swift files; build them for iOS targets only.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        build_swift(
            &registry.join("ios/swift/HyuskuiStoreKit.swift"),
            "HyuskuiStoreKit",
            "hyuskui_storekit",
            &["StoreKit"],
        );
        build_swift(
            &registry.join("ios/swift/HyuskuiQrScanner.swift"),
            "HyuskuiQrScanner",
            "hyuskui_qr_scanner",
            &["AVFoundation", "CoreMedia", "CoreVideo"],
        );
        build_swift(
            &registry.join("ios/swift/HyuskuiKeychain.swift"),
            "HyuskuiKeychain",
            "hyuskui_keychain",
            &["Security", "LocalAuthentication"],
        );
        build_swift(
            &registry.join("ios/swift/HyuskuiPush.swift"),
            "HyuskuiPush",
            "hyuskui_push",
            &["UserNotifications"],
        );
        // The Keychain refuses an app without an application identifier. On a device the
        // provisioning profile brings one; for the gallery's ad-hoc signed Simulator builds, embed
        // it the way Xcode does, as a section the Simulator reads in place of a signed one.
        let simulator = env::var("TARGET").is_ok_and(|t| t.ends_with("-sim"));
        let entitlements = manifest_dir.join("app/Simulator.entitlements");
        if simulator && entitlements.exists() {
            println!("cargo:rerun-if-changed={}", entitlements.display());
            println!(
                "cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__entitlements,{}",
                entitlements.display()
            );
        }
        // registry/ios/haptics.rs, share.rs and review.rs: UIKit's feedback generators, the
        // share sheet and StoreKit's review prompt.
        build_swift(
            &registry.join("ios/swift/HyuskuiHaptics.swift"),
            "HyuskuiHaptics",
            "hyuskui_haptics",
            &["UIKit"],
        );
        build_swift(
            &registry.join("ios/swift/HyuskuiShare.swift"),
            "HyuskuiShare",
            "hyuskui_share",
            &["UIKit", "LinkPresentation"],
        );
        build_swift(
            &registry.join("ios/swift/HyuskuiReview.swift"),
            "HyuskuiReview",
            "hyuskui_review",
            &["StoreKit"],
        );
        // registry/ios/nfc.rs: Core NFC's reader session.
        build_swift(
            &registry.join("ios/swift/HyuskuiNfc.swift"),
            "HyuskuiNfc",
            "hyuskui_nfc",
            &["CoreNFC"],
        );
    }

    let mut out = String::new();
    out.push_str(&format!(
        "#[path = {:?}]\npub mod theme;\n\n",
        registry.join("theme.rs").display().to_string()
    ));
    out.push_str(&format!(
        "#[path = {:?}]\npub mod icons;\n\n",
        registry.join("icons.rs").display().to_string()
    ));
    out.push_str(&format!(
        "#[allow(dead_code)]\n#[path = {:?}]\npub mod touch;\n\n",
        registry.join("touch.rs").display().to_string()
    ));

    out.push_str("pub mod ui {\n");
    for (stem, path) in rust_files(&registry.join("ui")) {
        out.push_str(&format!(
            "    #[path = {:?}]\n    pub mod {stem};\n",
            path.display().to_string()
        ));
    }
    out.push_str("}\n\n");

    // The iOS set, as `crate::ios::*`, the path `cargo hyuskui add ios/<name>` produces.
    out.push_str("#[allow(dead_code)]\npub mod ios {\n");
    for (stem, path) in rust_files(&registry.join("ios")) {
        out.push_str(&format!(
            "    #[path = {:?}]\n    pub mod {stem};\n",
            path.display().to_string()
        ));
    }
    out.push_str("}\n\n");

    // The Android set, as `crate::android::*`, the path `cargo hyuskui add android/<name>` produces.
    out.push_str("#[allow(dead_code)]\npub mod android {\n");
    for (stem, path) in rust_files(&registry.join("android")) {
        out.push_str(&format!(
            "    #[path = {:?}]\n    pub mod {stem};\n",
            path.display().to_string()
        ));
    }
    out.push_str("}\n\n");

    let examples = rust_files(&registry.join("examples"));
    out.push_str("#[allow(dead_code)]\npub mod examples {\n");
    for (stem, path) in &examples {
        out.push_str(&format!(
            "    #[path = {:?}]\n    pub mod {stem};\n",
            path.display().to_string()
        ));
    }
    // Extra examples: examples/<component>/<variant>.rs, routed as "<component>/<variant>".
    let mut variants: Vec<(String, String, PathBuf)> = Vec::new();
    for (component, dir) in &variant_dirs {
        out.push_str(&format!("    pub mod {component} {{\n"));
        for (stem, path) in rust_files(dir) {
            out.push_str(&format!(
                "        #[path = {:?}]\n        pub mod {stem};\n",
                path.display().to_string()
            ));
            variants.push((component.clone(), stem, path));
        }
        out.push_str("    }\n");
    }
    out.push_str("}\n\n");

    out.push_str("pub const DEMOS: &[&str] = &[");
    for (stem, _) in &examples {
        out.push_str(&format!("{:?}, ", stem.trim_end_matches("_demo")));
    }
    for (component, stem, _) in &variants {
        out.push_str(&format!("{:?}, ", format!("{component}/{stem}")));
    }
    out.push_str("];\n\n");

    out.push_str("pub fn demo(name: &str, cx: &mut gpui::App) -> Option<gpui::AnyView> {\n    match name {\n");
    let routes = examples
        .iter()
        .map(|(stem, path)| {
            (
                stem.trim_end_matches("_demo").to_string(),
                format!("examples::{stem}"),
                path.clone(),
            )
        })
        .chain(variants.iter().map(|(component, stem, path)| {
            (
                format!("{component}/{stem}"),
                format!("examples::{component}::{stem}"),
                path.clone(),
            )
        }));
    for (name, module, path) in routes {
        let source = fs::read_to_string(&path).unwrap();
        let arm = if let Some(view) = render_struct(&source) {
            format!("Some(cx.new(|_| {module}::{view}::default()).into())")
        } else if let Some((func, takes_args)) = demo_fn(&source) {
            let call = if takes_args {
                format!("{module}::{func}(window, cx)")
            } else {
                format!("{module}::{func}()")
            };
            format!(
                "Some(crate::stateless(cx, |window, cx| {{ let _ = (&window, &cx); gpui::IntoElement::into_any_element({call}) }}))"
            )
        } else {
            panic!(
                "{}: expected `impl Render for <View>` or `pub fn <name>(...) -> impl IntoElement`",
                path.display()
            );
        };
        out.push_str(&format!("        {name:?} => {arm},\n"));
    }
    out.push_str("        _ => None,\n    }\n}\n");

    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("registry.rs"), out).unwrap();
}

fn subdirs(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut dirs: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_string_lossy().into_owned();
            // Only folders named like Rust modules; skips tool state such as `.omc`.
            let module = name.starts_with(|c: char| c.is_ascii_lowercase())
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            (path.is_dir() && module).then_some((name, path))
        })
        .collect();
    dirs.sort();
    dirs
}

fn rust_files(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "rs").then(|| (path.file_stem().unwrap().to_string_lossy().into_owned(), path))
        })
        .collect();
    files.sort();
    files
}

fn render_struct(source: &str) -> Option<String> {
    let rest = &source[source.find("impl Render for ")? + "impl Render for ".len()..];
    Some(
        rest.split(|c: char| !c.is_alphanumeric() && c != '_')
            .next()?
            .to_string(),
    )
}

fn demo_fn(source: &str) -> Option<(String, bool)> {
    let rest = &source[source.find("pub fn ")? + "pub fn ".len()..];
    let name = rest.split('(').next()?.trim().to_string();
    let args = rest.split('(').nth(1)?.split(')').next()?.trim();
    Some((name, !args.is_empty()))
}

/// Compiles the StoreKit 2 shim into a static library and links it with the Swift runtime.
fn build_swift(source: &Path, module: &str, lib: &str, frameworks: &[&str]) {
    use std::process::Command;
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-env-changed=IPHONEOS_DEPLOYMENT_TARGET");
    let target = env::var("TARGET").unwrap();
    let simulator = target.ends_with("-sim") || target.starts_with("x86_64");
    let sdk = if simulator { "iphonesimulator" } else { "iphoneos" };
    let arch = if target.starts_with("x86_64") {
        "x86_64"
    } else {
        "arm64"
    };
    let os = env::var("IPHONEOS_DEPLOYMENT_TARGET").unwrap_or_else(|_| "15.0".into());
    let swift_target = format!("{arch}-apple-ios{os}{}", if simulator { "-simulator" } else { "" });
    let run = |cmd: &mut Command| {
        let out = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
        assert!(
            out.status.success(),
            "{cmd:?} failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let sdk_path = run(Command::new("xcrun").args(["--sdk", sdk, "--show-sdk-path"]));
    let swiftc = run(Command::new("xcrun").args(["--sdk", sdk, "--find", "swiftc"]));
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    run(Command::new(&swiftc)
        .args([
            "-parse-as-library",
            "-swift-version",
            "5",
            "-O",
            "-emit-library",
            "-static",
        ])
        .args(["-module-name", module, "-target", &swift_target, "-sdk", &sdk_path])
        .arg(source)
        .arg("-o")
        .arg(out_dir.join(format!("lib{lib}.a"))));
    // The Swift runtime ships in iOS; the toolchain holds the back-deployment shims it may need.
    let toolchain = Path::new(&swiftc).parent().unwrap().join("../lib/swift").join(sdk);
    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-search=native={}", toolchain.display());
    println!("cargo:rustc-link-search=native={sdk_path}/usr/lib/swift");
    println!("cargo:rustc-link-lib=static={lib}");
    for framework in frameworks {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
    println!("cargo:rustc-link-lib=dylib=swiftCore");
}
