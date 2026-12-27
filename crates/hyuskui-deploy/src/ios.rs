//! `deploy ios submit`: cargo build for the device, put the .app together, sign it for the App Store,
//! zip it into an .ipa and upload it with Apple's altool. No Xcode project is involved; Xcode's
//! command line tools (actool, codesign, altool) are.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::config::{IosConfig, Project};
use crate::creds::{self, AscKey};
use crate::signing::{self, Identity, Profile};
use crate::term::{self, step};
use crate::{IosSubmit, Options, asc, tools};

/// What submit needs from the project and keys, worked out once.
struct Plan<'a> {
    project: &'a Project,
    ios: &'a IosConfig,
    bundle_id: String,
    team: String,
    asc_app_id: Option<String>,
    key: Option<AscKey>,
}

/// The team: APPLE_TEAM_ID (env or asc.env), the submit profile's apple-team-id, then
/// [package.metadata.hyuskui.ios] team-id.
pub fn team(apple: &creds::Apple, profile_team: Option<&str>, ios: &IosConfig) -> Option<String> {
    apple
        .team_id
        .clone()
        .or_else(|| profile_team.map(str::to_string))
        .or_else(|| ios.team_id.clone())
        .filter(|t| !t.is_empty())
}

pub fn submit(options: &Options, args: &IosSubmit) -> Result<()> {
    if !cfg!(target_os = "macos") {
        bail!("iOS apps are built and signed on a Mac; run this on macOS");
    }
    let project = Project::find(options.path.as_deref())?;
    let ios = project.ios()?;
    let profile = project.profile(&options.profile)?.ios.unwrap_or_default();
    let apple = creds::apple();
    let bundle_id = ios
        .bundle_id
        .clone()
        .filter(|b| !b.is_empty())
        .context("set bundle-id in [package.metadata.hyuskui.ios]")?;
    let team = team(&apple, profile.apple_team_id.as_deref(), ios)
        .context("no Apple team ID: set APPLE_TEAM_ID in ~/.config/hyuskui/asc.env, or team-id in [package.metadata.hyuskui.ios]")?;
    let asc_app_id = apple
        .asc_app_id
        .clone()
        .or(profile.asc_app_id.clone())
        .filter(|a| !a.is_empty());
    if apple.key.is_none() && !options.dry_run {
        bail!(
            "no App Store Connect API key: set {} (env or {}). Run `cargo hyuskui deploy doctor` for the steps.",
            apple.missing.join(", "),
            apple.file.display()
        );
    }
    let plan = Plan {
        project: &project,
        ios,
        bundle_id,
        team,
        asc_app_id,
        key: apple.key,
    };

    term::line("");
    term::line(&format!(
        "  {} {}",
        term::bold(&plan.bundle_id),
        term::dim(&format!("profile {}", options.profile))
    ));
    let ipa = match (&args.file, args.latest) {
        (Some(path), _) => path.clone(),
        (None, true) => {
            let dir = project.target_dir()?.join("hyuskui");
            tools::newest(&dir, "ipa")
                .with_context(|| format!("no .ipa in {} yet; run submit without --latest", dir.display()))?
        }
        (None, false) => build(&plan, options, &args.build_number)?,
    };
    if !ipa.is_file() {
        bail!("{} doesn't exist", ipa.display());
    }

    let size = std::fs::metadata(&ipa)?.len();
    let fields = vec![
        term::Field::fixed("app", plan.bundle_id.clone()),
        term::Field::fixed(
            "file",
            format!("{} ({})", tools::file_name(&ipa), term::megabytes(size)),
        ),
        term::Field::fixed("in", tools::tilde(ipa.parent().unwrap_or(&ipa))),
        term::Field::fixed("lands in", "TestFlight, not App Review"),
    ];
    let check = |_: &[String]| -> Result<term::Check> {
        Ok(term::Check {
            title: "Upload to App Store Connect?".into(),
            warning: None,
            to_users: false,
        })
    };
    let answer = term::review(fields, check, options.dry_run, options.non_interactive)?;

    let altool = |action: &str| -> Command {
        let mut c = Command::new("xcrun");
        c.arg("altool").arg(action).arg(&ipa);
        if let Some(key) = &plan.key {
            c.args(["--api-key", &key.key_id, "--api-issuer", &key.issuer_id])
                .arg("--p8-file-path")
                .arg(&key.key_path);
        }
        c
    };
    if options.dry_run {
        term::line("");
        term::line(&format!("  {} nothing sent. Would run:", term::yellow("dry run:")));
        term::line(&format!(
            "    xcrun altool --validate-app {} --api-key … --api-issuer … --p8-file-path …",
            ipa.display()
        ));
        term::line(&format!(
            "    xcrun altool --upload-package {} --api-key … --api-issuer … --p8-file-path …{}{}",
            ipa.display(),
            plan.asc_app_id
                .as_ref()
                .map(|id| format!(" --apple-id {id}"))
                .unwrap_or_default(),
            if args.no_wait { "" } else { " --wait" }
        ));
        return Ok(());
    }
    if let term::Answer::Cancel = answer {
        term::line(&format!("  Not uploaded. The .ipa is at {}", ipa.display()));
        return Ok(());
    }

    term::doing("validating with Apple");
    tools::run(&mut altool("--validate-app")).context("Apple's validation failed; nothing was uploaded")?;
    step("validated");
    term::doing("uploading");
    let mut upload = altool("--upload-package");
    if let Some(id) = &plan.asc_app_id {
        // Ties the upload to this app, for teams with several apps.
        upload.args(["--apple-id", id]);
    }
    if !args.no_wait {
        upload.arg("--wait");
    }
    tools::run(&mut upload)?;
    if args.no_wait {
        step("uploaded; Apple is processing it, and TestFlight will show it when that's done");
    } else {
        step("processed; the build is in TestFlight");
    }
    Ok(())
}

/// Builds the .ipa and returns its path.
fn build(plan: &Plan, options: &Options, build_number: &str) -> Result<PathBuf> {
    let project = plan.project;
    let ios = plan.ios;
    let number = match build_number {
        "auto" => auto_build_number(plan, options)?,
        n => n
            .parse::<u64>()
            .map_err(|_| anyhow::anyhow!("--build-number takes a number or `auto`, not `{n}`"))?,
    };

    // Signing first: no point compiling for minutes to find there's no certificate.
    let identity = signing::distribution_identity(&plan.team).with_context(|| {
        format!(
            "no Apple Distribution certificate for team {} in the keychain. Run `cargo hyuskui deploy doctor` for the steps.",
            plan.team
        )
    })?;
    let (profiles, why) = allowing_app_entitlements(signing::installed_profiles(), project, ios)?;
    let profile = signing::app_store_profile(&profiles, &plan.team, &plan.bundle_id, &identity).with_context(|| {
        let why = why.map(|w| format!(" ({w})")).unwrap_or_default();
        format!(
            "no App Store provisioning profile for {} that includes {} and allows the app's entitlements{why}. Run `cargo hyuskui deploy doctor` for the steps.",
            plan.bundle_id, identity.name
        )
    })?;

    let binary = ios.binary(project);
    term::doing(&format!(
        "cargo build --release --target aarch64-apple-ios --bin {binary}"
    ));
    tools::run(
        tools::cargo()
            .args(["build", "--release", "--target", "aarch64-apple-ios", "--bin", binary])
            .env("IPHONEOS_DEPLOYMENT_TARGET", ios.deployment_target())
            .current_dir(&project.dir),
    )?;
    step("cargo build --release");

    let target = project.target_dir()?;
    let stage = target.join("hyuskui/ios");
    let _ = std::fs::remove_dir_all(&stage);
    let app = stage.join("Payload").join(format!("{binary}.app"));
    std::fs::create_dir_all(&app)?;
    std::fs::copy(target.join("aarch64-apple-ios/release").join(binary), app.join(binary))
        .with_context(|| format!("cargo built no `{binary}` binary; set binary in [package.metadata.hyuskui.ios]"))?;

    let mut extra = plist::Dictionary::new();
    if let Some(assets) = &ios.assets {
        let partial = stage.join("assets-info.plist");
        tools::output(
            Command::new("xcrun")
                .args(["actool"])
                .arg(project.file(assets))
                .arg("--compile")
                .arg(&app)
                .args([
                    "--platform",
                    "iphoneos",
                    "--minimum-deployment-target",
                    ios.deployment_target(),
                ])
                .args([
                    "--app-icon",
                    "AppIcon",
                    "--target-device",
                    "iphone",
                    "--output-partial-info-plist",
                ])
                .arg(&partial),
        )
        .context("actool couldn't compile the asset catalog")?;
        extra = plist::from_file(&partial)?;
        step("compiled the app icon");
    }
    if let Some(manifest) = &ios.privacy_manifest {
        std::fs::copy(project.file(manifest), app.join("PrivacyInfo.xcprivacy"))
            .with_context(|| format!("couldn't copy {manifest}"))?;
    }

    let info_plist = ios
        .info_plist
        .as_deref()
        .context("set info-plist in [package.metadata.hyuskui.ios]")?;
    let mut info: plist::Dictionary =
        plist::from_file(project.file(info_plist)).with_context(|| format!("couldn't read {info_plist}"))?;
    check_info(&info, &plan.bundle_id, binary)?;
    info.extend(extra);
    info.extend(store_keys(&project.version, number, ios.deployment_target())?);
    add_defaults(&mut info);
    plist::to_file_binary(app.join("Info.plist"), &info)?;

    sign(
        &app,
        &stage,
        &identity,
        profile,
        app_entitlements_file(project, ios)?.as_ref(),
    )?;
    step(&format!("signed with {} and {}", identity.name, profile.name));

    let ipa =
        tools::output_dir(project, options.dry_run)?.join(format!("{}-{}-{number}.ipa", project.name, project.version));
    let _ = std::fs::remove_file(&ipa);
    tools::output(
        Command::new("ditto")
            .args(["-c", "-k", "--norsrc", "--keepParent"])
            .arg(stage.join("Payload"))
            .arg(&ipa),
    )?;
    step(&format!("packaged {} {} ({number})", ipa.display(), project.version));
    Ok(ipa)
}

/// One more than the highest build App Store Connect has. Offline (`--dry-run`), it says so and
/// uses 1, since nothing may be sent.
fn auto_build_number(plan: &Plan, options: &Options) -> Result<u64> {
    if options.dry_run {
        term::line(&format!(
            "  {} --build-number auto asks App Store Connect; this dry run uses 1",
            term::dim("note:")
        ));
        return Ok(1);
    }
    let key = plan
        .key
        .as_ref()
        .context("--build-number auto needs the App Store Connect key")?;
    let app_id = match &plan.asc_app_id {
        Some(id) => id.clone(),
        None => {
            asc::find_app(key, &plan.bundle_id)?
                .with_context(|| {
                    format!(
                        "App Store Connect has no app for {}; create it first, or pass --build-number",
                        plan.bundle_id
                    )
                })?
                .id
        }
    };
    let next = asc::last_build_number(key, &app_id)?.map_or(1, |n| n + 1);
    step(&format!("build number {next} (App Store Connect's last plus one)"));
    Ok(next)
}

/// The Rust target for the iOS Simulator on this Mac.
pub fn simulator_target() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x86_64-apple-ios"
    } else {
        "aarch64-apple-ios-sim"
    }
}

/// Where a `dev` build runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dest {
    Simulator,
    Phone,
}

impl Dest {
    pub fn target(self) -> &'static str {
        match self {
            Dest::Simulator => simulator_target(),
            Dest::Phone => "aarch64-apple-ios",
        }
    }
    fn sdk(self) -> &'static str {
        match self {
            Dest::Simulator => "iphonesimulator",
            Dest::Phone => "iphoneos",
        }
    }
    fn platform(self) -> &'static str {
        match self {
            Dest::Simulator => "iPhoneSimulator",
            Dest::Phone => "iPhoneOS",
        }
    }
    fn stage(self) -> &'static str {
        match self {
            Dest::Simulator => "simulator",
            Dest::Phone => "phone",
        }
    }
}

/// The bundle ID: [package.metadata.hyuskui.ios] bundle-id, else the Info.plist's.
pub fn bundle_id(project: &Project) -> Result<String> {
    let ios = project.ios()?;
    if let Some(id) = ios.bundle_id.clone().filter(|b| !b.is_empty()) {
        return Ok(id);
    }
    let info_plist = ios
        .info_plist
        .as_deref()
        .context("set info-plist in [package.metadata.hyuskui.ios]")?;
    let info: plist::Dictionary =
        plist::from_file(project.file(info_plist)).with_context(|| format!("couldn't read {info_plist}"))?;
    Ok(info
        .get("CFBundleIdentifier")
        .and_then(|v| v.as_string())
        .context("set bundle-id in [package.metadata.hyuskui.ios]")?
        .to_string())
}

/// Builds the app in debug the way `dev` runs it: cargo build, the binary in a `.app` with the
/// project's Info.plist, icon and privacy manifest, then signed: ad hoc for the Simulator, with the
/// development identity and profile for a phone. Returns the `.app` and its bundle ID.
pub fn dev_app(
    project: &Project,
    dest: Dest,
    signer: Option<(&Identity, &Profile, &str)>,
) -> Result<(PathBuf, String)> {
    let ios = project.ios()?;
    let binary = ios.binary(project);
    let target = dest.target();
    term::doing(&format!("cargo build --target {target} --bin {binary}"));
    tools::run(
        tools::cargo()
            .args(["build", "--target", target, "--bin", binary])
            .env("IPHONEOS_DEPLOYMENT_TARGET", ios.deployment_target())
            .current_dir(&project.dir),
    )?;

    let out = project.target_dir()?;
    let stage = out.join("hyuskui").join(dest.stage());
    let app = stage.join(format!("{binary}.app"));
    let _ = std::fs::remove_dir_all(&app);
    std::fs::create_dir_all(&app)?;
    std::fs::copy(out.join(target).join("debug").join(binary), app.join(binary))
        .with_context(|| format!("cargo built no `{binary}` binary; set binary in [package.metadata.hyuskui.ios]"))?;

    let info_plist = ios
        .info_plist
        .as_deref()
        .context("set info-plist in [package.metadata.hyuskui.ios]")?;
    let mut info: plist::Dictionary =
        plist::from_file(project.file(info_plist)).with_context(|| format!("couldn't read {info_plist}"))?;
    let bundle_id = bundle_id(project)?;
    check_info(&info, &bundle_id, binary)?;
    if let Some(assets) = &ios.assets {
        let partial = stage.join("assets-info.plist");
        tools::output(
            Command::new("xcrun")
                .arg("actool")
                .arg(project.file(assets))
                .arg("--compile")
                .arg(&app)
                .args([
                    "--platform",
                    dest.sdk(),
                    "--minimum-deployment-target",
                    ios.deployment_target(),
                ])
                .args([
                    "--app-icon",
                    "AppIcon",
                    "--target-device",
                    "iphone",
                    "--output-partial-info-plist",
                ])
                .arg(&partial),
        )
        .context("actool couldn't compile the asset catalog")?;
        info.extend(plist::from_file::<_, plist::Dictionary>(&partial)?);
    }
    if let Some(manifest) = &ios.privacy_manifest {
        std::fs::copy(project.file(manifest), app.join("PrivacyInfo.xcprivacy"))
            .with_context(|| format!("couldn't copy {manifest}"))?;
    }
    let s = |v: &str| plist::Value::String(v.to_string());
    for (key, value) in [
        ("CFBundleShortVersionString", s(&project.version)),
        ("CFBundleVersion", s("1")),
        ("MinimumOSVersion", s(ios.deployment_target())),
        (
            "CFBundleSupportedPlatforms",
            plist::Value::Array(vec![s(dest.platform())]),
        ),
    ] {
        if !info.contains_key(key) {
            info.insert(key.to_string(), value);
        }
    }
    add_defaults(&mut info);
    plist::to_file_binary(app.join("Info.plist"), &info)?;
    match (dest, signer) {
        (Dest::Simulator, _) => {
            tools::output(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app))
                .context("couldn't sign the app for the Simulator")?;
        }
        (Dest::Phone, Some((identity, profile, team))) => {
            std::fs::copy(&profile.path, app.join("embedded.mobileprovision"))?;
            let entitlements = stage.join("entitlements.plist");
            let mut signed = signing::app_entitlements(profile, team, &bundle_id);
            if let Some(wanted) = app_entitlements_file(project, ios)? {
                signed = signing::with_app_entitlements(signed, profile, &wanted)?;
            }
            plist::to_file_xml(&entitlements, &plist::Value::Dictionary(signed))?;
            codesign(&app, identity, &entitlements)?;
        }
        (Dest::Phone, None) => bail!("a phone build needs a development identity and profile"),
    }
    Ok((app, bundle_id))
}

/// What `dev` needs to sign for a phone: the development identity, a profile that lists the phone,
/// and the team. Uses a profile already on this Mac when one fits. Otherwise makes one through the
/// App Store Connect API, after `confirm` says yes to what it will add to the account.
pub fn development_signing(
    project: &Project,
    udid: &str,
    phone: &str,
    fresh: bool,
    confirm: &dyn Fn(&str) -> bool,
) -> Result<(Identity, Profile, String)> {
    let ios = project.ios()?;
    let apple = creds::apple();
    let team = team(&apple, None, ios).context(
        "no Apple team ID: set APPLE_TEAM_ID in ~/.config/hyuskui/asc.env, or team-id in [package.metadata.hyuskui.ios]",
    )?;
    let bundle = bundle_id(project)?;
    let identities: Vec<Identity> = signing::identities()
        .into_iter()
        .filter(Identity::is_development)
        .collect();
    if identities.is_empty() {
        bail!(
            "no Apple Development certificate in the keychain. Make one in Xcode: Settings → Accounts → your team → Manage Certificates → + → Apple Development"
        );
    }
    // A profile made before a capability was turned on can't sign with it: make a new one instead.
    let (profiles, _) = allowing_app_entitlements(signing::installed_profiles(), project, ios)?;
    if !fresh
        && let Some((identity, profile)) = signing::development_profile(&profiles, &identities, &team, &bundle, udid)
    {
        return Ok((identity.clone(), profile.clone(), team));
    }

    let key = apple.key.as_ref().with_context(|| {
        format!(
            "no development profile for {bundle} lists {phone}. dev makes one with your App Store Connect API key: set {} (run `cargo hyuskui deploy doctor` for the steps), or open the app in Xcode once with automatic signing",
            apple.missing.join(", ")
        )
    })?;
    term::doing("looking up your Apple developer account");
    let token = asc::token(key)?;
    let certificates = asc::development_certificates(&token)?;
    let (identity, certificate) = identities
        .iter()
        .find_map(|i| {
            certificates
                .iter()
                .find(|(_, sha1)| *sha1 == i.sha1)
                .map(|(id, _)| (i.clone(), id.clone()))
        })
        .with_context(|| {
            format!(
                "none of the Apple Development certificates in your keychain belongs to team {team}. Make one in Xcode: Settings → Accounts → Manage Certificates"
            )
        })?;
    let record = asc::find_bundle_id(&token, &bundle)?.with_context(|| {
        format!(
            "team {team} has no App ID for {bundle}. Add it at developer.apple.com → Identifiers, then press p again"
        )
    })?;
    let device = asc::find_device(&token, udid)?;
    if device.as_ref().is_some_and(|d| !d.enabled) {
        bail!("{phone} is disabled in your Apple developer account. Enable it at developer.apple.com → Devices");
    }
    let name = format!(
        "hyuskui dev {bundle} {}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs()
    );
    let mut adds = Vec::new();
    if device.is_none() {
        adds.push(format!(
            "register {phone} ({udid}) as a development device: it uses one of the year's 100 iPhone slots, and can be disabled but not removed until the membership renews"
        ));
    }
    adds.push(format!(
        "create the development profile \"{name}\" for {bundle} (delete it any time at developer.apple.com → Profiles)"
    ));
    if !confirm(&format!(
        "To run on {phone}, dev will add to team {team}'s account:\n{}",
        adds.iter().map(|a| format!("  · {a}")).collect::<Vec<_>>().join("\n")
    )) {
        bail!("nothing was added to your Apple developer account");
    }
    if device.is_none() {
        asc::register_device(&token, udid, phone)?;
        term::step(&format!("registered {phone}"));
    }
    let devices = asc::enabled_devices(&token)?;
    let bytes = asc::create_development_profile(&token, &name, &record, &certificate, &devices)?;
    let dir = tools::home()
        .context("no home directory")?
        .join("Library/MobileDevice/Provisioning Profiles");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!(
        "hyuskui-dev-{}.mobileprovision",
        name.rsplit(' ').next().unwrap_or("0")
    ));
    std::fs::write(&path, &bytes)?;
    let profile = Profile::decode(&path)?;
    if let Some(wanted) = app_entitlements_file(project, ios)?
        && let Err(e) = signing::with_app_entitlements(plist::Dictionary::new(), &profile, &wanted)
    {
        bail!(
            "{e}. Apple made \"{name}\" without it, so the App ID is missing the capability: turn it on, then press p again (delete \"{name}\" at developer.apple.com → Profiles)"
        );
    }
    if !profile.devices.iter().any(|d| d.eq_ignore_ascii_case(udid)) {
        bail!(
            "Apple made the profile, but {phone} isn't in it yet. Apple can take 24 to 72 hours to add a new device to a new or renewed membership; press p again later"
        );
    }
    term::step(&format!("created the development profile \"{name}\""));
    Ok((identity, profile, team))
}

fn check_info(info: &plist::Dictionary, bundle_id: &str, binary: &str) -> Result<()> {
    let get = |k: &str| info.get(k).and_then(|v| v.as_string()).unwrap_or_default().to_string();
    if get("CFBundleIdentifier") != bundle_id {
        bail!(
            "Info.plist's CFBundleIdentifier is `{}`, but bundle-id is `{bundle_id}`",
            get("CFBundleIdentifier")
        );
    }
    if get("CFBundleExecutable") != binary {
        bail!(
            "Info.plist's CFBundleExecutable is `{}`, but the binary is `{binary}`",
            get("CFBundleExecutable")
        );
    }
    Ok(())
}

/// The version, and the keys Xcode adds to every App Store build that App Store Connect checks.
fn store_keys(version: &str, build: u64, deployment_target: &str) -> Result<plist::Dictionary> {
    let sdk = |flag: &str| {
        tools::output(Command::new("xcrun").args(["--sdk", "iphoneos", flag])).map(|s| s.trim().to_string())
    };
    let sdk_version = sdk("--show-sdk-version")?;
    let sdk_build = sdk("--show-sdk-build-version")?;
    let xcode = tools::output(Command::new("xcodebuild").arg("-version"))?;
    let (xcode_version, xcode_build) = parse_xcode_version(&xcode).context("couldn't read xcodebuild -version")?;
    let os_build = tools::output(Command::new("sw_vers").arg("-buildVersion"))?
        .trim()
        .to_string();
    let mut d = plist::Dictionary::new();
    let s = |v: &str| plist::Value::String(v.to_string());
    d.insert("CFBundleShortVersionString".into(), s(version));
    d.insert("CFBundleVersion".into(), s(&build.to_string()));
    d.insert("MinimumOSVersion".into(), s(deployment_target));
    d.insert(
        "CFBundleSupportedPlatforms".into(),
        plist::Value::Array(vec![s("iPhoneOS")]),
    );
    d.insert("DTPlatformName".into(), s("iphoneos"));
    d.insert("DTPlatformVersion".into(), s(&sdk_version));
    d.insert("DTPlatformBuild".into(), s(&sdk_build));
    d.insert("DTSDKName".into(), s(&format!("iphoneos{sdk_version}")));
    d.insert("DTSDKBuild".into(), s(&sdk_build));
    d.insert("DTXcode".into(), s(&xcode_version));
    d.insert("DTXcodeBuild".into(), s(&xcode_build));
    d.insert("DTCompiler".into(), s("com.apple.compilers.llvm.clang.1_0"));
    d.insert("BuildMachineOSBuild".into(), s(&os_build));
    Ok(d)
}

/// Keys Xcode's app template puts in every Info.plist, added only when the app's own plist leaves
/// them out. App Store Connect rejects an arm64 binary without `UIRequiredDeviceCapabilities`.
fn add_defaults(info: &mut plist::Dictionary) {
    let defaults = [
        (
            "UIDeviceFamily",
            plist::Value::Array(vec![plist::Value::Integer(1.into())]),
        ),
        (
            "UIRequiredDeviceCapabilities",
            plist::Value::Array(vec![plist::Value::String("arm64".into())]),
        ),
    ];
    for (key, value) in defaults {
        if !info.contains_key(key) {
            info.insert(key.into(), value);
        }
    }
}

/// `Xcode 26.4\nBuild version 17E192` → ("2640", "17E192"), as Xcode writes DTXcode.
fn parse_xcode_version(text: &str) -> Option<(String, String)> {
    let mut lines = text.lines();
    let version = lines.next()?.strip_prefix("Xcode ")?.trim();
    let build = lines.next()?.strip_prefix("Build version ")?.trim().to_string();
    let mut parts = version.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let (major, minor, patch) = (parts.next()?, parts.next().unwrap_or(0), parts.next().unwrap_or(0));
    Some((
        format!("{major:02}{minor}{patch}").trim_start_matches('0').to_string(),
        build,
    ))
}

/// The profiles that allow every entitlement in the app's `entitlements` file, and why the first
/// one left out was, to show when none is left.
pub(crate) fn allowing_app_entitlements(
    profiles: Vec<Profile>,
    project: &Project,
    ios: &IosConfig,
) -> Result<(Vec<Profile>, Option<String>)> {
    let Some(wanted) = app_entitlements_file(project, ios)? else {
        return Ok((profiles, None));
    };
    let mut why = None;
    let kept = profiles
        .into_iter()
        .filter(
            |p| match signing::with_app_entitlements(plist::Dictionary::new(), p, &wanted) {
                Ok(_) => true,
                Err(e) => {
                    why.get_or_insert_with(|| e.to_string());
                    false
                }
            },
        )
        .collect();
    Ok((kept, why))
}

/// The app's `entitlements` file, if it names one.
fn app_entitlements_file(project: &Project, ios: &IosConfig) -> Result<Option<plist::Dictionary>> {
    ios.entitlements
        .as_ref()
        .map(|file| plist::from_file(project.file(file)).with_context(|| format!("couldn't read {file}")))
        .transpose()
}

/// Embeds the profile and signs with its entitlements, and the app's own where it names them.
fn sign(
    app: &Path,
    stage: &Path,
    identity: &Identity,
    profile: &Profile,
    wanted: Option<&plist::Dictionary>,
) -> Result<()> {
    std::fs::copy(&profile.path, app.join("embedded.mobileprovision"))?;
    let entitlements = stage.join("entitlements.plist");
    let mut signed = profile.entitlements.clone();
    if let Some(wanted) = wanted {
        signed = signing::with_app_entitlements(signed, profile, wanted)?;
    }
    plist::to_file_xml(&entitlements, &plist::Value::Dictionary(signed))?;
    codesign(app, identity, &entitlements)
}

fn codesign(app: &Path, identity: &Identity, entitlements: &Path) -> Result<()> {
    tools::output(
        Command::new("codesign")
            .args([
                "--force",
                "--sign",
                &identity.sha1,
                "--generate-entitlement-der",
                "--entitlements",
            ])
            .arg(entitlements)
            .arg(app),
    )
    .context("codesign failed")?;
    tools::output(Command::new("codesign").args(["--verify", "--strict"]).arg(app))
        .context("the signature doesn't verify")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_dtxcode_the_way_xcode_does() {
        assert_eq!(
            parse_xcode_version("Xcode 26.4\nBuild version 17E192\n"),
            Some(("2640".into(), "17E192".into()))
        );
        assert_eq!(
            parse_xcode_version("Xcode 16.2.1\nBuild version 16C5032a"),
            Some(("1621".into(), "16C5032a".into()))
        );
        assert_eq!(
            parse_xcode_version("Xcode 9.4\nBuild version 9F1027a"),
            Some(("940".into(), "9F1027a".into()))
        );
    }

    #[test]
    fn fills_in_xcode_defaults_without_overriding_the_app() {
        let mut info = plist::Dictionary::new();
        info.insert("UIDeviceFamily".into(), plist::Value::Array(vec![1.into(), 2.into()]));
        add_defaults(&mut info);
        assert_eq!(
            info["UIDeviceFamily"].as_array().unwrap().len(),
            2,
            "the app's own value stays"
        );
        assert_eq!(
            info["UIRequiredDeviceCapabilities"].as_array().unwrap()[0].as_string(),
            Some("arm64")
        );
    }

    #[test]
    fn info_plist_must_match_the_config() {
        let mut info = plist::Dictionary::new();
        info.insert("CFBundleIdentifier".into(), "com.example.app".into());
        info.insert("CFBundleExecutable".into(), "app".into());
        assert!(check_info(&info, "com.example.app", "app").is_ok());
        assert!(check_info(&info, "com.example.other", "app").is_err());
        assert!(check_info(&info, "com.example.app", "other").is_err());
    }

    #[test]
    fn the_team_comes_from_env_then_profile_then_config() {
        let apple = |team: Option<&str>| creds::Apple {
            key: None,
            missing: vec![],
            team_id: team.map(str::to_string),
            asc_app_id: None,
            file: PathBuf::new(),
        };
        let ios = IosConfig {
            team_id: Some("CONFIG".into()),
            ..Default::default()
        };
        assert_eq!(team(&apple(Some("ENV")), Some("PROFILE"), &ios).as_deref(), Some("ENV"));
        assert_eq!(team(&apple(None), Some("PROFILE"), &ios).as_deref(), Some("PROFILE"));
        assert_eq!(team(&apple(None), None, &ios).as_deref(), Some("CONFIG"));
        let blank = IosConfig {
            team_id: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(team(&apple(None), None, &blank), None);
    }
}
