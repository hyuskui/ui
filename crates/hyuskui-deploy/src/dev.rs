//! `cargo hyuskui dev`: run the app on the iOS Simulator, an iPhone, an Android emulator or an
//! Android phone from one terminal, like `npx expo start`. `i`, `p` and `a` build and open it, `r`
//! rebuilds, and a saved source file rebuilds whatever is open. The app's own logs scroll above
//! the menu.
//!
//! On the iOS Simulator and Android, an app set up like the template (a `hot-reload` feature, a
//! src/dev.rs bin and a Dioxus.toml) runs under `dx serve --hot-patch` (see hot.rs): a save is
//! patched into the running app, which keeps its state. Otherwise, and on an iPhone, every build is
//! a real one (cargo, then a `.app` or a debug APK), so a change takes as long as an incremental
//! build plus an install. An iPhone needs a
//! development profile that lists it; dev uses one on this Mac, or makes one through the App Store
//! Connect API after asking.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Context, Result, anyhow, bail};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::config::{AndroidConfig, Project};
use crate::term::{self, bold, dim, green, red, yellow};
use crate::{DevArgs, Options, android, hot, ios, tools};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Platform {
    Ios,
    Iphone,
    Android,
}

impl Platform {
    fn name(self) -> &'static str {
        match self {
            Platform::Ios => "iOS",
            Platform::Iphone => "iPhone",
            Platform::Android => "Android",
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Platform::Ios => "ios",
            Platform::Iphone => "iphone",
            Platform::Android => "android",
        }
    }
}

// ---- what to do next: kept free of I/O so it can be tested ----

#[derive(Debug, PartialEq)]
enum Input {
    Open(Platform),
    Rebuild,
    ToggleWatch,
    Quit,
    Saved,
    Built(Platform),
    Lost(Platform),
}

#[derive(Debug, PartialEq)]
enum Effect {
    Build(Platform),
    StopBuild,
    Quit,
}

/// Which platforms are open, which one is building, and what waits for it. One build runs at a
/// time: cargo locks the target directory anyway, and two installs fighting over one terminal
/// would be unreadable. Anything asked for meanwhile waits and runs once.
#[derive(Debug)]
struct State {
    open: BTreeSet<Platform>,
    building: Option<Platform>,
    /// In the order asked for, each once.
    waiting: Vec<Platform>,
    watch: bool,
    /// Open under dx, which patches saves itself: a save doesn't rebuild these.
    hot: BTreeSet<Platform>,
}

impl State {
    fn new(watch: bool) -> State {
        State {
            open: BTreeSet::new(),
            building: None,
            waiting: Vec::new(),
            watch,
            hot: BTreeSet::new(),
        }
    }

    fn handle(&mut self, input: Input) -> Vec<Effect> {
        match input {
            Input::Open(p) => {
                self.open.insert(p);
                self.ask(p)
            }
            Input::Rebuild => self.ask_open(),
            Input::Saved if self.watch => {
                let cold: Vec<Platform> = self.open.iter().copied().filter(|p| !self.hot.contains(p)).collect();
                cold.into_iter().flat_map(|p| self.ask(p)).collect()
            }
            Input::Saved => Vec::new(),
            Input::ToggleWatch => {
                self.watch = !self.watch;
                Vec::new()
            }
            Input::Quit => {
                let mut effects = Vec::new();
                if self.building.take().is_some() {
                    effects.push(Effect::StopBuild);
                }
                self.waiting.clear();
                effects.push(Effect::Quit);
                effects
            }
            Input::Built(p) => {
                if self.building == Some(p) {
                    self.building = None;
                }
                self.next()
            }
            Input::Lost(p) => {
                self.open.remove(&p);
                self.hot.remove(&p);
                self.waiting.retain(|&w| w != p);
                Vec::new()
            }
        }
    }

    fn ask_open(&mut self) -> Vec<Effect> {
        let open: Vec<Platform> = self.open.iter().copied().collect();
        open.into_iter().flat_map(|p| self.ask(p)).collect()
    }

    fn ask(&mut self, p: Platform) -> Vec<Effect> {
        if self.building.is_some() {
            if !self.waiting.contains(&p) {
                self.waiting.push(p);
            }
            return Vec::new();
        }
        self.building = Some(p);
        vec![Effect::Build(p)]
    }

    fn next(&mut self) -> Vec<Effect> {
        if self.waiting.is_empty() {
            return Vec::new();
        }
        let p = self.waiting.remove(0);
        self.ask(p)
    }
}

// ---- devices ----

#[derive(Clone, Debug)]
struct Simulator {
    udid: String,
    name: String,
    booted: bool,
    runtime: String,
}

/// Simulators that can run iPhone apps, the newest runtime last.
fn simulators() -> Vec<Simulator> {
    let Ok(out) = tools::output(Command::new("xcrun").args(["simctl", "list", "devices", "available", "-j"])) else {
        return Vec::new();
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&out) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (runtime, devices) in json["devices"].as_object().into_iter().flatten() {
        if !runtime.contains("iOS") {
            continue;
        }
        for d in devices.as_array().into_iter().flatten() {
            let name = d["name"].as_str().unwrap_or_default().to_string();
            if !name.starts_with("iPhone") {
                continue;
            }
            found.push(Simulator {
                udid: d["udid"].as_str().unwrap_or_default().to_string(),
                name,
                booted: d["state"] == "Booted",
                runtime: runtime.clone(),
            });
        }
    }
    found.sort_by_key(|s| tools::version_key(&s.runtime));
    found
}

/// The simulator to run on: the one `--device` names, else the booted one with the newest iOS,
/// else the newest iPhone, booted now.
fn pick_simulator(wanted: Option<&str>) -> Result<Simulator> {
    let all = simulators();
    if all.is_empty() {
        bail!("no iPhone simulators. Add one in Xcode: Window → Devices and Simulators → Simulators");
    }
    let chosen = match wanted {
        Some(w) => all
            .iter()
            .rev()
            .find(|s| s.udid == w || s.name == w)
            .cloned()
            .with_context(|| format!("no simulator called {w}; `xcrun simctl list devices` lists them"))?,
        None => match all.iter().rev().find(|s| s.booted) {
            Some(s) => s.clone(),
            None => all.last().cloned().unwrap(),
        },
    };
    if !chosen.booted {
        term::doing(&format!("booting {}", chosen.name));
        tools::output(Command::new("xcrun").args(["simctl", "boot", &chosen.udid]))?;
        tools::output(Command::new("xcrun").args(["simctl", "bootstatus", &chosen.udid, "-b"]))?;
    }
    // Opening Simulator.app shows the device; it is harmless when it is already open.
    let _ = Command::new("open").args(["-a", "Simulator"]).status();
    Ok(chosen)
}

fn adb() -> Command {
    let mut c = Command::new(
        tools::android_home()
            .map(|h| h.join("platform-tools/adb"))
            .filter(|p| p.exists())
            .unwrap_or_else(|| "adb".into()),
    );
    c.stdin(Stdio::null());
    c
}

/// Serials of attached emulators and phones that are ready.
fn android_devices() -> Vec<String> {
    tools::any_output(adb().arg("devices"))
        .map(|out| parse_adb_devices(&out))
        .unwrap_or_default()
}

fn parse_adb_devices(out: &str) -> Vec<String> {
    out.lines()
        .skip(1)
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            let serial = parts.next()?;
            (parts.next() == Some("device")).then(|| serial.to_string())
        })
        .collect()
}

/// The device to run on: `--device`, else the only one attached, else an emulator started from
/// the first virtual device.
fn pick_android(wanted: Option<&str>) -> Result<String> {
    let attached = android_devices();
    if let Some(w) = wanted {
        if attached.iter().any(|d| d == w) {
            return Ok(w.to_string());
        }
        bail!("{w} isn't attached (adb devices lists: {})", attached.join(", "));
    }
    if let Some(first) = attached.first() {
        if attached.len() > 1 {
            term::line(&format!(
                "  {} {} devices attached; using {first}. Choose with --device <serial>.",
                dim("note:"),
                attached.len()
            ));
        }
        return Ok(first.clone());
    }
    let emulator = tools::android_home()
        .map(|h| h.join("emulator/emulator"))
        .filter(|p| p.exists())
        .context("no emulator or phone attached, and no Android emulator installed. Plug in a phone with USB debugging on, or start an emulator in Android Studio's Device Manager")?;
    let avds = tools::any_output(Command::new(&emulator).arg("-list-avds")).unwrap_or_default();
    let avd = avds
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("INFO"))
        .context("no emulator or phone attached, and no virtual device to start. Create one in Android Studio's Device Manager")?
        .to_string();
    term::doing(&format!("starting the {avd} emulator"));
    // Its own process group, untracked: the emulator keeps running when dev quits.
    let mut start = Command::new(&emulator);
    start
        .args(["-avd", &avd])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        start.process_group(0);
    }
    start.spawn().context("couldn't start the emulator")?;
    let since = Instant::now();
    loop {
        if let Some(serial) = android_devices().into_iter().next() {
            let booted = tools::any_output(adb().args(["-s", &serial, "shell", "getprop", "sys.boot_completed"]));
            if booted.is_some_and(|b| b.trim() == "1") {
                return Ok(serial);
            }
        }
        if since.elapsed() > Duration::from_secs(180) {
            bail!("the {avd} emulator didn't finish booting in 3 minutes");
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// A paired iPhone, from `devicectl list devices`.
#[derive(Clone, Debug, PartialEq)]
struct Phone {
    /// The hardware UDID, which Apple's provisioning uses.
    udid: String,
    name: String,
    developer_mode: bool,
}

/// Paired iPhones. Pairing alone doesn't mean it's reachable now; installing finds that out.
fn paired_iphones(scratch: &Path) -> Vec<Phone> {
    let _ = std::fs::create_dir_all(scratch);
    let json = scratch.join(format!("devices-{}.json", std::process::id()));
    let ran = tools::any_output(
        Command::new("xcrun")
            .args(["devicectl", "list", "devices", "--quiet", "--json-output"])
            .arg(&json),
    );
    let text = std::fs::read_to_string(&json).unwrap_or_default();
    let _ = std::fs::remove_file(&json);
    if ran.is_none() && text.is_empty() {
        return Vec::new();
    }
    parse_devices(&text)
}

fn parse_devices(text: &str) -> Vec<Phone> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    v["result"]["devices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|d| {
            d["hardwareProperties"]["platform"] == "iOS"
                && d["hardwareProperties"]["deviceType"] == "iPhone"
                && d["connectionProperties"]["pairingState"] == "paired"
        })
        .filter_map(|d| {
            Some(Phone {
                udid: d["hardwareProperties"]["udid"].as_str()?.to_string(),
                name: d["deviceProperties"]["name"].as_str().unwrap_or("iPhone").to_string(),
                developer_mode: d["deviceProperties"]["developerModeStatus"] == "enabled",
            })
        })
        .collect()
}

fn pick_phone(phones: Vec<Phone>, wanted: Option<&str>) -> Result<Phone> {
    if let Some(w) = wanted {
        return phones
            .into_iter()
            .find(|p| p.name == w || p.udid.eq_ignore_ascii_case(w))
            .with_context(|| format!("no paired iPhone named or with the UDID `{w}`"));
    }
    match phones.len() {
        0 => bail!(
            "no paired iPhone. Connect it with a cable, unlock it and tap Trust, then press p again. After that it works over Wi-Fi too"
        ),
        1 => Ok(phones.into_iter().next().unwrap()),
        _ => bail!(
            "{} iPhones are paired ({}); pick one with --phone",
            phones.len(),
            phones.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ")
        ),
    }
}

// ---- building and launching ----

/// What the running app writes, streamed above the menu until the next launch replaces it.
#[derive(Default)]
struct Logs {
    children: BTreeMap<Platform, u32>,
}

/// Where each platform runs, chosen on its first build.
#[derive(Default)]
struct Targets {
    simulator: Option<Simulator>,
    iphone: Option<Phone>,
    android: Option<String>,
}

struct Session {
    root: Project,
    args: DevArgs,
    targets: Mutex<Targets>,
    logs: Mutex<Logs>,
    /// Files whose change means a rebuild, per platform, from cargo's dep-info after each build.
    watched: Mutex<BTreeMap<Platform, Vec<PathBuf>>>,
    /// Where a build asks the loop a yes-or-no question; none without a terminal.
    ask: Option<Sender<Event2>>,
    /// --new-profile asks for one new profile per run, not one per build.
    made_profile: std::sync::atomic::AtomicBool,
    /// Platforms running under dx, and those already told why they don't.
    hot: Mutex<BTreeSet<Platform>>,
    hot_noted: Mutex<BTreeSet<Platform>>,
}

impl Session {
    fn new(root: Project, args: DevArgs, ask: Option<Sender<Event2>>) -> Session {
        Session {
            root,
            args,
            targets: Mutex::new(Targets::default()),
            logs: Mutex::new(Logs::default()),
            watched: Mutex::new(BTreeMap::new()),
            ask,
            made_profile: std::sync::atomic::AtomicBool::new(false),
            hot: Mutex::new(BTreeSet::new()),
            hot_noted: Mutex::new(BTreeSet::new()),
        }
    }

    /// Asks in the terminal and waits for y or n. Without a terminal the answer is no.
    fn confirm(&self, question: &str) -> bool {
        let Some(ask) = &self.ask else {
            term::line(&format!("  {question}"));
            term::line("  dev needs a terminal to ask; run it in one and press y");
            return false;
        };
        let (tx, rx) = mpsc::channel();
        if ask.send(Event2::Ask(question.to_string(), tx)).is_err() {
            return false;
        }
        rx.recv().unwrap_or(false)
    }

    fn scratch(&self) -> PathBuf {
        self.root
            .target_dir()
            .unwrap_or_else(|_| self.root.dir.join("target"))
            .join("hyuskui")
    }
}

enum Event2 {
    Built(Platform, Result<String>),
    Ask(String, Sender<bool>),
}

fn spawn_build(session: Arc<Session>, platform: Platform, tx: Sender<Event2>) {
    std::thread::spawn(move || {
        let since = Instant::now();
        let result = match platform {
            Platform::Ios => run_ios(&session),
            Platform::Iphone => run_iphone(&session),
            Platform::Android => run_android(&session),
        }
        .map(|on| format!("{on} in {:.1}s", since.elapsed().as_secs_f64()));
        let _ = tx.send(Event2::Built(platform, result));
    });
}

fn run_ios(session: &Session) -> Result<String> {
    if !cfg!(target_os = "macos") {
        bail!("the iOS Simulator needs a Mac");
    }
    let project = session.root.for_ios()?;
    let sim = {
        let known = session.targets.lock().unwrap().simulator.clone();
        match known {
            Some(s) => s,
            None => {
                let s = pick_simulator(session.args.device.as_deref())?;
                session.targets.lock().unwrap().simulator = Some(s.clone());
                s
            }
        }
    };
    // dx installs on "the" booted simulator and can't be pointed at one, so with several booted it
    // could patch a different one than dev opened.
    let booted = simulators().iter().filter(|s| s.booted).count();
    let blocker = (booted > 1).then(|| {
        format!("{booted} simulators are booted, and dx can't be pointed at one; shut down the others to hot reload")
    });
    if let Some(hot) = hot_for(session, Platform::Ios, &project, blocker) {
        let result = run_ios_hot(session, &project, &hot, &sim);
        if result.is_err() {
            session.hot.lock().unwrap().remove(&Platform::Ios);
        }
        return result;
    }
    let (app, bundle_id) = ios::dev_app(&project, ios::Dest::Simulator, None)?;
    term::step(&format!("built {}", tools::file_name(&app)));
    remember_sources(
        session,
        Platform::Ios,
        &project,
        &dep_info_dir(&project, ios::Dest::Simulator.target(), "debug"),
    );

    stop_logs(session, Platform::Ios);
    term::doing(&format!("installing on {}", sim.name));
    tools::output(Command::new("xcrun").args(["simctl", "install", &sim.udid]).arg(&app))
        .with_context(|| format!("couldn't install on {}", sim.name))?;
    // --console streams the app's stdout and stderr through simctl until the app exits;
    // --terminate-running-process relaunches it when it is already running.
    let mut launch = Command::new("xcrun");
    launch.args([
        "simctl",
        "launch",
        "--console",
        "--terminate-running-process",
        &sim.udid,
        &bundle_id,
    ]);
    stream_logs(session, Platform::Ios, launch, None)?;
    term::step_done();
    Ok(format!("opened on {}", sim.name))
}

/// The project's hot reload setup when it has one and --no-hot is off. Says once per platform why
/// it rebuilds instead.
fn hot_for(session: &Session, platform: Platform, project: &Project, blocker: Option<String>) -> Option<hot::Hot> {
    // Without a terminal nothing would stop dx or show its output, so dev builds as before.
    session.ask.as_ref()?;
    let result = if session.args.no_hot {
        Err(anyhow!("--no-hot"))
    } else if let Some(blocker) = blocker {
        Err(anyhow!(blocker))
    } else {
        hot::check(project)
    };
    match result {
        Ok(h) => {
            session.hot.lock().unwrap().insert(platform);
            // dx watches the sources itself.
            session.watched.lock().unwrap().remove(&platform);
            Some(h)
        }
        Err(e) => {
            session.hot.lock().unwrap().remove(&platform);
            if !session.args.no_hot && session.hot_noted.lock().unwrap().insert(platform) {
                term::line(&format!(
                    "  {} {} rebuilds on save instead of hot reloading: {e:#}",
                    dim("note:"),
                    platform.name()
                ));
            }
            None
        }
    }
}

/// The app under `dx serve --hot-patch` on the booted simulator. dx keeps running as the
/// platform's log stream; a rebuild (r) starts it again.
fn run_ios_hot(session: &Session, project: &Project, hot: &hot::Hot, sim: &Simulator) -> Result<String> {
    stop_logs(session, Platform::Ios);
    let mut dx = hot::serve(project, hot, "ios", hot::free_port()?);
    dx.env("IPHONEOS_DEPLOYMENT_TARGET", project.ios()?.deployment_target());
    term::doing("dx serve --hot-patch --platform ios");
    let (_, events) = stream(session, Platform::Ios, dx, None, Some(DX_READY.to_string()))?;
    wait_ready(
        session,
        Platform::Ios,
        events,
        Some(DX_FAILED),
        Duration::from_secs(1800),
    )?;
    term::step_done();
    Ok(format!("opened on {} with hot reload", sim.name))
}

fn run_android_hot(session: &Session, project: &Project, hot: &hot::Hot, serial: &str) -> Result<String> {
    stop_logs(session, Platform::Android);
    let port = hot::free_port()?;
    term::doing("setting up dx's Android project");
    hot::prepare_android(project, hot, serial, port)?;
    let mut dx = hot::serve(project, hot, "android", port);
    hot::android_env(&mut dx, serial)?;
    term::doing("dx serve --hot-patch --platform android");
    let (pid, events) = stream(session, Platform::Android, dx, None, Some(DX_READY.to_string()))?;
    // Guard the port from dx's start: the app can connect as soon as dx installs it.
    hot::guard_android(
        serial.to_string(),
        port,
        hot.app_id.clone(),
        move || RUNNING.lock().unwrap().contains(&pid),
        move || tools::stop(pid),
    );
    let events = wait_ready(
        session,
        Platform::Android,
        events,
        Some(DX_FAILED),
        Duration::from_secs(1800),
    )?;
    // dx says "launching app" before it installs; the app's process is what shows it opened. dx
    // keeps running when the install fails, so its output says that.
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut failed = Vec::new();
    loop {
        while let Ok(Launch::Line(line)) = events.try_recv() {
            if line.contains("ERROR") {
                failed.push(line);
            }
        }
        if !failed.is_empty() {
            stop_logs(session, Platform::Android);
            let storage = failed.iter().any(|l| l.contains("INSUFFICIENT_STORAGE"));
            bail!(
                "{}{}",
                failed.join("\n"),
                if storage {
                    format!(
                        "\nThe device is out of space: replacing the dev build needs room for two of its ~80 MB. Uninstall the old one (adb -s {serial} uninstall {}) or other apps, and press a",
                        hot.app_id
                    )
                } else {
                    String::new()
                }
            );
        }
        let running = tools::any_output(adb().args(["-s", serial, "shell", "pidof", &hot.app_id]))
            .is_some_and(|p| !p.trim().is_empty());
        if running {
            break;
        }
        if !RUNNING.lock().unwrap().contains(&pid) {
            bail!("dx stopped before the app opened; its output is above");
        }
        if Instant::now() > deadline {
            stop_logs(session, Platform::Android);
            bail!("{} didn't open on {serial} within 2 minutes", hot.app_id);
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    term::step_done();
    Ok(format!("opened on {serial} with hot reload"))
}

fn run_iphone(session: &Session) -> Result<String> {
    if !cfg!(target_os = "macos") {
        bail!("an iPhone build needs a Mac");
    }
    let project = session.root.for_ios()?;
    let phone = {
        let known = session.targets.lock().unwrap().iphone.clone();
        match known {
            Some(p) => p,
            None => {
                term::doing("looking for a paired iPhone");
                let p = pick_phone(paired_iphones(&session.scratch()), session.args.phone.as_deref())?;
                session.targets.lock().unwrap().iphone = Some(p.clone());
                p
            }
        }
    };
    if !phone.developer_mode {
        session.targets.lock().unwrap().iphone = None;
        bail!(
            "Developer Mode is off on {}. Turn it on in Settings → Privacy & Security → Developer Mode, let the phone restart, then press p again",
            phone.name
        );
    }
    // Signing first: no point compiling to find there's no profile.
    let (identity, profile, team) = ios::development_signing(
        &project,
        &phone.udid,
        &phone.name,
        session.args.new_profile && !session.made_profile.swap(true, std::sync::atomic::Ordering::SeqCst),
        &|q| session.confirm(q),
    )?;
    term::step(&format!("signing with \"{}\"", profile.name));
    let (app, bundle_id) = ios::dev_app(&project, ios::Dest::Phone, Some((&identity, &profile, &team)))?;
    term::step(&format!("built {}", tools::file_name(&app)));
    remember_sources(
        session,
        Platform::Iphone,
        &project,
        &dep_info_dir(&project, ios::Dest::Phone.target(), "debug"),
    );

    stop_logs(session, Platform::Iphone);
    term::doing(&format!("installing on {}", phone.name));
    tools::output(
        Command::new("xcrun")
            .args([
                "devicectl",
                "device",
                "install",
                "app",
                "--timeout",
                "180",
                "--device",
                &phone.udid,
            ])
            .arg(&app),
    )
    .map_err(|e| phone_error(&phone, "install", e))?;
    // --console streams the app's output until it exits; --terminate-existing relaunches it.
    let mut launch = Command::new("xcrun");
    launch.args([
        "devicectl",
        "device",
        "process",
        "launch",
        "--console",
        "--terminate-existing",
        "--device",
        &phone.udid,
        &bundle_id,
    ]);
    term::doing(&format!("opening on {}", phone.name));
    stream_logs_until(
        session,
        Platform::Iphone,
        launch,
        "Launched application",
        None,
        Duration::from_secs(60),
    )
    .map_err(|e| phone_error(&phone, "open the app", e))?;
    term::step_done();
    Ok(format!("opened on {}", phone.name))
}

/// devicectl's errors, with what to do about the usual ones.
fn phone_error(phone: &Phone, what: &str, e: anyhow::Error) -> anyhow::Error {
    let text = format!("{e:#}");
    let lower = text.to_lowercase();
    let hint = if lower.contains("locked") {
        format!("unlock {} and press p again", phone.name)
    } else if lower.contains("developer mode") {
        format!(
            "turn on Developer Mode on {}: Settings → Privacy & Security → Developer Mode",
            phone.name
        )
    } else if lower.contains("timed out") || lower.contains("not connected") || lower.contains("unavailable") {
        format!(
            "{} isn't reachable. Unlock it and keep it on the same Wi-Fi as this Mac, or connect the cable",
            phone.name
        )
    } else if lower.contains("provision") {
        "the profile doesn't cover this phone or app; check that the phone is enabled at developer.apple.com → Devices"
            .into()
    } else {
        String::new()
    };
    // devicectl's whole answer is already in the log above; keep its one ERROR line here.
    let reason = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("ERROR:").map(str::trim))
        .unwrap_or_else(|| text.lines().next().unwrap_or_default());
    if hint.is_empty() {
        anyhow::anyhow!("couldn't {what} on {}: {reason}", phone.name)
    } else {
        let _ = reason;
        anyhow::anyhow!("couldn't {what} on {}: {hint}", phone.name)
    }
}

/// The application ID suffix of dev builds: `.preview` unless the project says otherwise.
fn id_suffix(project: &Project, root: &Project) -> Result<String> {
    let suffix = project
        .dev
        .android_id_suffix
        .clone()
        .or_else(|| root.dev.android_id_suffix.clone())
        .unwrap_or_else(|| ".preview".into());
    if !suffix.is_empty()
        && !(suffix.starts_with('.')
            && suffix[1..]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.'))
    {
        bail!(
            "android-id-suffix must look like `.preview` (a dot, then letters, digits and underscores), not `{suffix}`"
        );
    }
    Ok(suffix)
}

fn run_android(session: &Session) -> Result<String> {
    let project = session.root.for_android()?;
    let config: AndroidConfig = project.android()?.clone();
    let serial = {
        let known = session.targets.lock().unwrap().android.clone();
        match known {
            Some(s) if android_devices().contains(&s) => s,
            _ => {
                let s = pick_android(session.args.device.as_deref())?;
                session.targets.lock().unwrap().android = Some(s.clone());
                s
            }
        }
    };
    if let Some(hot) = hot_for(session, Platform::Android, &project, None) {
        let result = run_android_hot(session, &project, &hot, &serial);
        if result.is_err() {
            session.hot.lock().unwrap().remove(&Platform::Android);
        }
        return result;
    }
    let shell = |args: &[&str]| -> Result<String> { tools::output(adb().args(["-s", &serial, "shell"]).args(args)) };
    let abi = shell(&["getprop", "ro.product.cpu.abi"])?.trim().to_string();
    let rust_target = crate::config::rust_target(&abi)
        .with_context(|| format!("{serial} is {abi}, which cargo ndk can't build for"))?;
    android::build_rust(&project, &config, std::slice::from_ref(&abi))?;
    term::step(&format!("cargo build --release ({abi})"));
    remember_sources(
        session,
        Platform::Android,
        &project,
        &dep_info_dir(&project, rust_target, "release"),
    );

    let suffix = id_suffix(&project, &session.root)?;
    let mut gradle_args = vec!["assembleDebug".to_string()];
    if !suffix.is_empty() {
        let script = project.target_dir()?.join("hyuskui/dev-id.gradle");
        std::fs::create_dir_all(script.parent().unwrap())?;
        std::fs::write(
            &script,
            format!(
                "// Written by cargo hyuskui dev: dev builds install next to the store build.\nallprojects {{ pluginManager.withPlugin(\"com.android.application\") {{ android {{ defaultConfig {{ applicationIdSuffix \"{suffix}\" }} }} }} }}\n"
            ),
        )?;
        gradle_args.push("-I".into());
        gradle_args.push(script.display().to_string());
    }
    term::doing("gradlew assembleDebug");
    tools::run(&mut android::gradle(&project, &config, &gradle_args)?)?;
    let outputs = project.file(config.gradle_dir()).join("app/build/outputs/apk/debug");
    let (app_id, apk) = read_output_metadata(&outputs)?;
    term::step(&format!("packaged {app_id}"));

    // The old copy is about to be replaced; its end isn't news.
    stop_logs(session, Platform::Android);
    term::doing(&format!("installing on {serial}"));
    let install = adb().args(["-s", &serial, "install", "-r", "-t"]).arg(&apk).output()?;
    let said = String::from_utf8_lossy(&install.stdout).to_string() + &String::from_utf8_lossy(&install.stderr);
    if !install.status.success() || said.contains("Failure") {
        if said.contains("INSTALL_FAILED_UPDATE_INCOMPATIBLE") {
            bail!(
                "{app_id} on {serial} is signed with another key, likely the store build. dev never removes it. \
                 Keep a suffix (android-id-suffix in [package.metadata.hyuskui.dev]), or remove it yourself with\n\n    adb -s {serial} uninstall {app_id}\n"
            );
        }
        bail!("adb install failed: {}", said.trim());
    }

    let activity = shell(&[
        "cmd",
        "package",
        "resolve-activity",
        "--brief",
        "-c",
        "android.intent.category.LAUNCHER",
        &app_id,
    ])?
    .lines()
    .last()
    .filter(|l| l.contains('/'))
    .map(|l| l.trim().to_string())
    .with_context(|| format!("{app_id} has no launcher activity"))?;
    let mut pid = None;
    let pid_of = || -> Option<String> {
        shell(&["pidof", &app_id])
            .ok()
            .and_then(|p| p.split_whitespace().next().map(str::to_string))
    };
    // A busy emulator can miss Android's deadline for the first frame, and Android then kills the
    // app. `-W` waits for that frame, so a missed start shows here and gets one more try.
    for attempt in 0..2 {
        shell(&["am", "force-stop", &app_id])?;
        term::doing(&format!("opening {app_id}"));
        let said = shell(&["am", "start", "-W", "-n", &activity]).unwrap_or_default();
        std::thread::sleep(Duration::from_millis(1500));
        if said.contains("Status: ok")
            && let Some(p) = pid_of()
        {
            pid = Some(p);
            break;
        }
        if attempt == 0 {
            term::line(&format!(
                "  {} {serial} didn't show the app in time; trying once more",
                dim("note:")
            ));
        }
    }
    let pid = pid.with_context(|| format!("{app_id} didn't start on {serial}; `adb -s {serial} logcat` shows why"))?;
    let mut logcat = adb();
    logcat.args(["-s", &serial, "logcat", "-v", "tag", &format!("--pid={pid}"), "*:I"]);
    let log_pid = stream_logs(session, Platform::Android, logcat, Some(format!("{app_id} exited")))?;
    // logcat --pid keeps running after the app dies; end it then, so dev says the app exited.
    let (serial2, app_id2) = (serial.clone(), app_id.clone());
    std::thread::spawn(move || {
        while tools::is_tracked(log_pid) {
            std::thread::sleep(Duration::from_secs(2));
            let now = tools::any_output(adb().args(["-s", &serial2, "shell", "pidof", &app_id2]));
            if !now.is_some_and(|p| p.split_whitespace().any(|p| p == pid)) && tools::is_tracked(log_pid) {
                tools::stop(log_pid);
            }
        }
    });
    term::step_done();
    Ok(format!("opened on {serial}"))
}

/// Gradle's `output-metadata.json`: the application ID it built and the APK's file.
fn read_output_metadata(dir: &Path) -> Result<(String, PathBuf)> {
    let path = dir.join("output-metadata.json");
    let json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&path).with_context(|| format!("gradle wrote no {}", path.display()))?,
    )?;
    let app_id = json["applicationId"]
        .as_str()
        .context("no applicationId in output-metadata.json")?;
    let file = json["elements"][0]["outputFile"]
        .as_str()
        .context("no outputFile in output-metadata.json")?;
    Ok((app_id.to_string(), dir.join(file)))
}

/// Runs a log command in the background, printing each line above the menu tagged with its
/// platform until it ends.
fn stream_logs(session: &Session, platform: Platform, command: Command, on_exit: Option<String>) -> Result<u32> {
    stream(session, platform, command, on_exit, None).map(|(pid, _)| pid)
}

/// Like `stream_logs`, but waits until a line containing `ready` shows the launch worked, and
/// fails with the command's own output if it exits first, prints `fail`, or `limit` passes.
fn stream_logs_until(
    session: &Session,
    platform: Platform,
    command: Command,
    ready: &str,
    fail: Option<&str>,
    limit: Duration,
) -> Result<()> {
    let (_, events) = stream(session, platform, command, None, Some(ready.to_string()))?;
    wait_ready(session, platform, events, fail, limit).map(|_| ())
}

/// The lines dx prints once the app is built, and when a build fails.
const DX_READY: &str = "launching app";
const DX_FAILED: &str = "Build failed";

/// Waits for a stream's ready line, failing as `stream_logs_until` describes.
fn wait_ready(
    session: &Session,
    platform: Platform,
    events: Option<Receiver<Launch>>,
    fail: Option<&str>,
    limit: Duration,
) -> Result<Receiver<Launch>> {
    let events = events.context("no readiness channel")?;
    let mut seen = Vec::new();
    let deadline = Instant::now() + limit;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match events.recv_timeout(left) {
            Ok(Launch::Line(l)) => {
                let failed = fail.is_some_and(|f| l.contains(f));
                seen.push(l);
                if seen.len() > 12 {
                    seen.remove(0);
                }
                if failed {
                    stop_logs(session, platform);
                    bail!("{}", seen.join("\n"));
                }
            }
            Ok(Launch::Ready) => return Ok(events),
            Ok(Launch::Exited) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                bail!(
                    "{}",
                    if seen.is_empty() {
                        "it exited without saying why".into()
                    } else {
                        seen.join("\n")
                    }
                )
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                stop_logs(session, platform);
                bail!("timed out after {}s waiting for the app to start", limit.as_secs())
            }
        }
    }
}

enum Launch {
    Line(String),
    Ready,
    Exited,
}

#[allow(clippy::type_complexity)]
fn stream(
    session: &Session,
    platform: Platform,
    mut command: Command,
    on_exit: Option<String>,
    ready: Option<String>,
) -> Result<(u32, Option<Receiver<Launch>>)> {
    tools::own_group(&mut command);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("couldn't start the app's log")?;
    let pid = child.id();
    tools::track(pid);
    RUNNING.lock().unwrap().insert(pid);
    session.logs.lock().unwrap().children.insert(platform, pid);
    let tag = platform.tag();
    let (ready_tx, ready_rx) = match &ready {
        Some(_) => {
            let (tx, rx) = mpsc::channel();
            (Some(tx), Some(rx))
        }
        None => (None, None),
    };
    let pipes: Vec<Box<dyn Read + Send>> = vec![
        Box::new(child.stdout.take().context("no stdout")?),
        Box::new(child.stderr.take().context("no stderr")?),
    ];
    let launched = Arc::new(std::sync::atomic::AtomicBool::new(ready.is_none()));
    let mut readers = Vec::new();
    for pipe in pipes {
        let ready_tx = ready_tx.clone();
        let ready = ready.clone();
        let launched = launched.clone();
        readers.push(std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                let line = term::strip_ansi(&line);
                let line = line.trim_end();
                if let (Some(tx), Some(marker)) = (&ready_tx, &ready) {
                    let _ = tx.send(if line.contains(marker.as_str()) {
                        launched.store(true, std::sync::atomic::Ordering::SeqCst);
                        Launch::Ready
                    } else {
                        Launch::Line(line.to_string())
                    });
                }
                // Before the launch, devicectl talks about tunnels and disk images; only the app's
                // own output belongs above the menu. A failed launch reports its reason instead.
                let quiet = !launched.load(std::sync::atomic::Ordering::SeqCst);
                if !quiet
                    && !line.is_empty()
                    && !line.starts_with("--------- beginning of")
                    && !line.contains("Launched application")
                {
                    term::line(&format!("  {} {line}", dim(&format!("{tag:>7} │"))));
                }
            }
        }));
    }
    std::thread::spawn(move || {
        for r in readers {
            let _ = r.join();
        }
        let _ = child.wait();
        tools::untrack(pid);
        RUNNING.lock().unwrap().remove(&pid);
        if let Some(tx) = ready_tx {
            let _ = tx.send(Launch::Exited);
        }
        let still_current = !STOPPED.lock().unwrap().remove(&pid);
        if still_current {
            EXITED.lock().unwrap().push((platform, pid));
        }
        // A launch that never started is reported as the build's error, not as an exit.
        if still_current && launched.load(std::sync::atomic::Ordering::SeqCst) {
            match on_exit {
                Some(text) => term::line(&format!("  {} {text}", yellow("●"))),
                None => term::line(&format!("  {} the {} app exited", yellow("●"), tag)),
            }
        }
    });
    Ok((pid, ready_rx))
}

/// Log streams ended on purpose (a relaunch, quitting), which shouldn't print "exited".
static STOPPED: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

/// Every streamed command still running, whether or not it has a process group of its own.
static RUNNING: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

/// Streams that ended on their own. Under hot reload that means dx is gone, so the loop stops
/// counting the platform as open.
static EXITED: Mutex<Vec<(Platform, u32)>> = Mutex::new(Vec::new());

fn stop_logs(session: &Session, platform: Platform) {
    if let Some(pid) = session.logs.lock().unwrap().children.remove(&platform) {
        STOPPED.lock().unwrap().insert(pid);
        tools::stop(pid);
    }
}

// ---- watching for saves ----

/// Where cargo writes the dep-info (`.d`) files of the final artifacts for this target.
fn dep_info_dir(project: &Project, triple: &str, profile: &str) -> PathBuf {
    project
        .target_dir()
        .unwrap_or_else(|_| project.dir.join("target"))
        .join(triple)
        .join(profile)
}

/// After a build: every source file cargo compiled into it (from its `.d` files, which include
/// path dependencies outside the crate), the manifest, and the app's platform files.
fn remember_sources(session: &Session, platform: Platform, project: &Project, dep_dir: &Path) {
    let mut files: BTreeSet<PathBuf> = BTreeSet::new();
    for entry in std::fs::read_dir(dep_dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "d")
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            files.extend(
                parse_dep_info(&text)
                    .into_iter()
                    .filter(|f| !f.starts_with(home_cargo())),
            );
        }
    }
    files.insert(project.file("Cargo.toml"));
    match platform {
        Platform::Ios | Platform::Iphone => {
            if let Some(ios) = &project.ios {
                for f in [&ios.info_plist, &ios.privacy_manifest, &ios.entitlements]
                    .into_iter()
                    .flatten()
                {
                    files.insert(project.file(f));
                }
                if let Some(assets) = &ios.assets {
                    files.extend(walk_files(&project.file(assets), &[]));
                }
            }
        }
        Platform::Android => {
            if let Some(android) = &project.android {
                let app = project.file(android.gradle_dir()).join("app");
                files.insert(app.join("build.gradle.kts"));
                files.insert(app.join("build.gradle"));
                // jniLibs is what cargo ndk writes; watching it would rebuild forever.
                files.extend(walk_files(&app.join("src"), &["jniLibs"]));
            }
        }
    }
    session
        .watched
        .lock()
        .unwrap()
        .insert(platform, files.into_iter().collect());
}

fn home_cargo() -> PathBuf {
    tools::home()
        .map(|h| h.join(".cargo"))
        .unwrap_or_else(|| PathBuf::from("/nonexistent"))
}

/// The prerequisites in a Makefile-style dep-info file: `out: a b\ with\ space c`.
fn parse_dep_info(text: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for line in text.replace("\\\n", " ").lines() {
        let Some((_, deps)) = line.split_once(": ") else {
            continue;
        };
        let mut current = String::new();
        let mut chars = deps.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\\' if chars.peek() == Some(&' ') => {
                    current.push(' ');
                    chars.next();
                }
                ' ' => {
                    if !current.is_empty() {
                        files.push(PathBuf::from(std::mem::take(&mut current)));
                    }
                }
                c => current.push(c),
            }
        }
        if !current.is_empty() {
            files.push(PathBuf::from(current));
        }
    }
    files.sort();
    files.dedup();
    files
}

fn walk_files(dir: &Path, skip: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') || skip.iter().any(|s| name == *s) {
            continue;
        }
        if path.is_dir() {
            out.extend(walk_files(&path, skip));
        } else {
            out.push(path);
        }
    }
    out
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Which open platforms have a watched file that changed since `snapshot`.
fn changed(watched: &BTreeMap<Platform, Vec<PathBuf>>, snapshot: &mut BTreeMap<PathBuf, Option<SystemTime>>) -> bool {
    let mut any = false;
    for files in watched.values() {
        for f in files {
            let now = modified(f);
            match snapshot.get(f) {
                Some(before) if *before != now => any = true,
                None => {}
                _ => continue,
            }
            snapshot.insert(f.clone(), now);
        }
    }
    any
}

// ---- the loop ----

pub fn run(options: &Options, args: &DevArgs) -> Result<i32> {
    let root = Project::find(options.path.as_deref())?;
    let first: Vec<Platform> = [
        (args.ios, Platform::Ios),
        (args.iphone, Platform::Iphone),
        (args.android, Platform::Android),
    ]
    .into_iter()
    .filter_map(|(on, p)| on.then_some(p))
    .collect();
    if !term::start_dev() {
        if first.is_empty() {
            bail!(
                "dev needs a terminal for its keys. Without one, pass --ios, --iphone or --android to build, open and stream the app's logs"
            );
        }
        return plain(root, args.clone(), first);
    }
    tools::group_children();
    let (tx, rx): (Sender<Event2>, Receiver<Event2>) = mpsc::channel();
    let session = Arc::new(Session::new(root, args.clone(), Some(tx.clone())));
    let result = event_loop(&session, first, tx, rx);
    tools::stop_all();
    hot::remove_forwards();
    term::finish();
    result.map(|_| 0)
}

/// Without a terminal: build and open each platform asked for once, then stream logs until killed.
fn plain(root: Project, args: DevArgs, platforms: Vec<Platform>) -> Result<i32> {
    let session = Session::new(root, args, None);
    for p in platforms {
        let since = Instant::now();
        match p {
            Platform::Ios => run_ios(&session),
            Platform::Iphone => run_iphone(&session),
            Platform::Android => run_android(&session),
        }
        .with_context(|| format!("{} failed", p.name()))?;
        term::line(&format!(
            "  {} {} ready in {:.1}s",
            green("✓"),
            p.name(),
            since.elapsed().as_secs_f64()
        ));
    }
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

fn event_loop(session: &Arc<Session>, first: Vec<Platform>, tx: Sender<Event2>, rx: Receiver<Event2>) -> Result<()> {
    let mut asking: Option<Sender<bool>> = None;
    let mut state = State::new(!session.args.no_watch);
    let mut snapshot: BTreeMap<PathBuf, Option<SystemTime>> = BTreeMap::new();
    let mut last_scan = Instant::now();
    let mut last_devices = Instant::now();
    let iphones: Arc<Mutex<Vec<Phone>>> = Arc::default();
    {
        let iphones = iphones.clone();
        let scratch = session.scratch();
        std::thread::spawn(move || *iphones.lock().unwrap() = paired_iphones(&scratch));
    }

    term::line(&format!(
        "  {} {}  {}",
        bold("hyuskui dev"),
        session.root.name,
        dim(&tools::tilde(&session.root.dir))
    ));
    let mut pending: Vec<Effect> = first.into_iter().flat_map(|p| state.handle(Input::Open(p))).collect();
    loop {
        for effect in pending.drain(..) {
            match effect {
                Effect::Build(p) => {
                    term::line(&format!(
                        "  {} {}",
                        bold("›"),
                        match p {
                            Platform::Ios => "building for the iOS Simulator",
                            Platform::Iphone => "building for the iPhone",
                            Platform::Android => "building for Android",
                        }
                    ));
                    spawn_build(session.clone(), p, tx.clone());
                }
                Effect::StopBuild => tools::stop_all(),
                Effect::Quit => return Ok(()),
            }
        }
        footer(
            session,
            &state,
            &iphones.lock().unwrap(),
            snapshot.len(),
            asking.is_some(),
        );

        if event::poll(Duration::from_millis(50))?
            && let Event::Key(key) = event::read()?
        {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if let Some(answer) = asking.take() {
                match key.code {
                    KeyCode::Char('y') => {
                        let _ = answer.send(true);
                        continue;
                    }
                    KeyCode::Char('n') | KeyCode::Esc => {
                        let _ = answer.send(false);
                        continue;
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        let _ = answer.send(false);
                    }
                    _ => {
                        asking = Some(answer);
                        continue;
                    }
                }
            }
            let input = match key.code {
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Input::Quit),
                KeyCode::Char('q') | KeyCode::Esc => Some(Input::Quit),
                KeyCode::Char('i') => Some(Input::Open(Platform::Ios)),
                KeyCode::Char('p') => Some(Input::Open(Platform::Iphone)),
                KeyCode::Char('a') => Some(Input::Open(Platform::Android)),
                KeyCode::Char('r') => Some(Input::Rebuild),
                KeyCode::Char('w') => Some(Input::ToggleWatch),
                _ => None,
            };
            if let Some(input) = input {
                if input == Input::Rebuild && state.open.is_empty() {
                    term::line(&format!("  {} nothing is open yet: press i, p or a", dim("note:")));
                }
                pending.extend(state.handle(input));
            }
        }
        while let Ok(event) = rx.try_recv() {
            let (p, result) = match event {
                Event2::Ask(question, answer) => {
                    for l in question.lines() {
                        term::line(&format!("  {l}"));
                    }
                    term::line(&format!("  {} add it   {} don't", bold("y"), bold("n")));
                    asking = Some(answer);
                    continue;
                }
                Event2::Built(p, result) => (p, result),
            };
            match result {
                Ok(text) => term::line(&format!("  {} {} {text}", green("✓"), p.name())),
                Err(e) => {
                    term::step_done();
                    term::line(&format!(
                        "  {} {} {}",
                        red("✗"),
                        p.name(),
                        first_line(&format!("{e:#}"))
                    ));
                    for more in format!("{e:#}").lines().skip(1) {
                        term::line(&format!("    {more}"));
                    }
                    // Phone errors say what to do themselves; saving won't help those.
                    if state.watch && !format!("{e:#}").contains("press p again") {
                        term::line(&format!("  {} fix it and save to try again, or press r", dim("…")));
                    }
                }
            }
            state.hot = session.hot.lock().unwrap().clone();
            // Sources read by this build are now known; take their times as the baseline.
            let watched = session.watched.lock().unwrap().clone();
            changed(&watched, &mut snapshot);
            pending.extend(state.handle(Input::Built(p)));
        }
        let exited: Vec<(Platform, u32)> = EXITED.lock().unwrap().drain(..).collect();
        for (p, pid) in exited {
            if !state.hot.contains(&p) {
                continue;
            }
            {
                let mut logs = session.logs.lock().unwrap();
                if logs.children.get(&p) == Some(&pid) {
                    logs.children.remove(&p);
                }
            }
            session.hot.lock().unwrap().remove(&p);
            state.hot.remove(&p);
            let key = match p {
                Platform::Android => "a",
                _ => "i",
            };
            term::line(&format!(
                "  {} {} hot reload stopped; press {key} to start it again",
                yellow("●"),
                p.name()
            ));
            pending.extend(state.handle(Input::Lost(p)));
        }
        if last_scan.elapsed() > Duration::from_millis(500) {
            last_scan = Instant::now();
            let watched = session.watched.lock().unwrap().clone();
            // A platform starting under dx is hot before its build finishes.
            state.hot = session.hot.lock().unwrap().clone();
            let cold_open = state.open.iter().any(|p| !state.hot.contains(p));
            if changed(&watched, &mut snapshot) && state.watch && cold_open {
                term::line(&format!("  {} saved; rebuilding", dim("…")));
                pending.extend(state.handle(Input::Saved));
            }
        }
        if last_devices.elapsed() > Duration::from_secs(3)
            && state.open.contains(&Platform::Android)
            && state.building.is_none()
        {
            last_devices = Instant::now();
            let serial = session.targets.lock().unwrap().android.clone();
            if let Some(serial) = serial
                && !android_devices().contains(&serial)
            {
                term::line(&format!(
                    "  {} {serial} went away; press a to pick a device again",
                    yellow("●")
                ));
                stop_logs(session, Platform::Android);
                session.targets.lock().unwrap().android = None;
                pending.extend(state.handle(Input::Lost(Platform::Android)));
            }
        }
    }
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or(text)
}

fn footer(session: &Session, state: &State, iphones: &[Phone], watching: usize, asking: bool) {
    if asking {
        term::footer(vec![
            format!("  {} dev is asking above", yellow("?")),
            format!("  {} yes   {} no", bold("y"), bold("n")),
        ]);
        return;
    }
    let targets = session.targets.lock().unwrap();
    let mut status = Vec::new();
    for p in [Platform::Ios, Platform::Iphone, Platform::Android] {
        if p == Platform::Iphone && iphones.is_empty() && !state.open.contains(&p) && targets.iphone.is_none() {
            continue;
        }
        let dot = if state.building == Some(p) {
            yellow("●")
        } else if state.open.contains(&p) {
            green("●")
        } else {
            dim("○")
        };
        let place = match p {
            Platform::Ios => targets.simulator.as_ref().map(|s| s.name.clone()),
            Platform::Iphone => targets.iphone.as_ref().or(iphones.first()).map(|p| p.name.clone()),
            Platform::Android => targets.android.clone(),
        };
        status.push(format!(
            "{dot} {}{}",
            p.name(),
            place.map(|n| dim(&format!(" {n}"))).unwrap_or_default()
        ));
    }
    let hot: Vec<&str> = state
        .open
        .iter()
        .filter(|p| state.hot.contains(p))
        .map(|p| p.name())
        .collect();
    let all_hot = !hot.is_empty() && state.open.iter().all(|p| state.hot.contains(p));
    let watch = if all_hot {
        format!("{} hot reload on save", hot.join(" and "))
    } else if state.watch {
        if watching > 0 {
            format!("rebuilds on save ({watching} files)")
        } else {
            "rebuilds on save".into()
        }
    } else {
        "save does nothing (w turns rebuild on save back on)".into()
    };
    let watch = if !hot.is_empty() && !all_hot {
        format!("{} hot reload; {watch}", hot.join(" and "))
    } else {
        watch
    };
    let lines = vec![
        format!("  {}   {}", status.join("   "), dim(&watch)),
        format!(
            "  {} iOS Simulator  {} iPhone  {} Android  {} rebuild  {} watch  {} quit",
            bold("i"),
            bold("p"),
            bold("a"),
            bold("r"),
            bold("w"),
            bold("q")
        ),
    ];
    drop(targets);
    term::footer(lines);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_platform_whose_dx_stopped_is_no_longer_open_or_hot() {
        let mut s = State::new(true);
        s.handle(Input::Open(Platform::Android));
        s.handle(Input::Built(Platform::Android));
        s.hot.insert(Platform::Android);
        s.handle(Input::Lost(Platform::Android));
        assert!(s.open.is_empty() && s.hot.is_empty());
        assert_eq!(s.handle(Input::Saved), vec![]);
        // a starts it again.
        assert_eq!(
            s.handle(Input::Open(Platform::Android)),
            vec![Effect::Build(Platform::Android)]
        );
    }

    #[test]
    fn a_save_rebuilds_only_what_dx_doesnt_patch() {
        let mut s = State::new(true);
        s.handle(Input::Open(Platform::Ios));
        s.handle(Input::Built(Platform::Ios));
        s.handle(Input::Open(Platform::Iphone));
        s.handle(Input::Built(Platform::Iphone));
        s.hot.insert(Platform::Ios);
        assert_eq!(s.handle(Input::Saved), vec![Effect::Build(Platform::Iphone)]);
        s.handle(Input::Built(Platform::Iphone));
        // r still restarts everything, dx included.
        assert_eq!(s.handle(Input::Rebuild), vec![Effect::Build(Platform::Ios)]);
        assert_eq!(s.waiting, vec![Platform::Iphone]);
    }

    #[test]
    fn one_build_at_a_time_and_saves_during_it_rebuild_once() {
        let mut s = State::new(true);
        assert_eq!(s.handle(Input::Open(Platform::Ios)), vec![Effect::Build(Platform::Ios)]);
        assert_eq!(s.handle(Input::Open(Platform::Android)), vec![]);
        assert_eq!(s.handle(Input::Saved), vec![]);
        assert_eq!(s.handle(Input::Rebuild), vec![]);
        // iOS done: Android runs, then iOS once more for the save.
        assert_eq!(
            s.handle(Input::Built(Platform::Ios)),
            vec![Effect::Build(Platform::Android)]
        );
        assert_eq!(
            s.handle(Input::Built(Platform::Android)),
            vec![Effect::Build(Platform::Ios)]
        );
        assert_eq!(s.handle(Input::Built(Platform::Ios)), vec![]);
    }

    #[test]
    fn saving_with_watch_off_or_nothing_open_builds_nothing() {
        let mut s = State::new(true);
        assert_eq!(s.handle(Input::Saved), vec![]);
        s.handle(Input::Open(Platform::Android));
        s.handle(Input::Built(Platform::Android));
        s.handle(Input::ToggleWatch);
        assert_eq!(s.handle(Input::Saved), vec![]);
        assert_eq!(s.handle(Input::Rebuild), vec![Effect::Build(Platform::Android)]);
    }

    #[test]
    fn quitting_mid_build_stops_it_and_drops_what_waits() {
        let mut s = State::new(true);
        s.handle(Input::Open(Platform::Ios));
        s.handle(Input::Open(Platform::Android));
        assert_eq!(s.handle(Input::Quit), vec![Effect::StopBuild, Effect::Quit]);
        assert!(s.waiting.is_empty());
    }

    #[test]
    fn a_device_that_goes_away_stops_being_rebuilt() {
        let mut s = State::new(true);
        s.handle(Input::Open(Platform::Android));
        s.handle(Input::Built(Platform::Android));
        s.handle(Input::Lost(Platform::Android));
        assert_eq!(s.handle(Input::Saved), vec![]);
        assert_eq!(
            s.handle(Input::Open(Platform::Android)),
            vec![Effect::Build(Platform::Android)]
        );
    }

    #[test]
    fn reads_cargos_dep_info() {
        let text = "/t/debug/app: /src/main.rs /my\\ dir/lib.rs \\\n /reg/button.rs\n\n/src/main.rs:\n";
        assert_eq!(
            parse_dep_info(text),
            vec![
                PathBuf::from("/my dir/lib.rs"),
                PathBuf::from("/reg/button.rs"),
                PathBuf::from("/src/main.rs")
            ]
        );
    }

    #[test]
    fn lists_only_ready_android_devices() {
        let out =
            "List of devices attached\nemulator-5554\tdevice\nR58M\tunauthorized\nabc device usb:1 model:Pixel\n\n";
        assert_eq!(parse_adb_devices(out), vec!["emulator-5554", "abc"]);
    }

    #[test]
    fn a_save_is_a_changed_time_on_a_file_seen_before() {
        let dir = std::env::temp_dir().join(format!("hyuskui-dev-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("main.rs");
        std::fs::write(&file, "fn main() {}").unwrap();
        let watched = BTreeMap::from([(Platform::Ios, vec![file.clone()])]);
        let mut snapshot = BTreeMap::new();
        assert!(
            !changed(&watched, &mut snapshot),
            "the first look only takes a baseline"
        );
        assert!(!changed(&watched, &mut snapshot));
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(SystemTime::now() + Duration::from_secs(5))
            .unwrap();
        assert!(changed(&watched, &mut snapshot));
        assert!(!changed(&watched, &mut snapshot));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_paired_iphones_out_of_devicectl() {
        let json = r#"{"result":{"devices":[
 {"hardwareProperties":{"platform":"iOS","deviceType":"iPhone","udid":"00008101-AAAA"},
  "deviceProperties":{"name":"Jo's iPhone","developerModeStatus":"enabled"},
  "connectionProperties":{"pairingState":"paired"}},
 {"hardwareProperties":{"platform":"iOS","deviceType":"iPad","udid":"X"},
  "deviceProperties":{"name":"iPad"},"connectionProperties":{"pairingState":"paired"}},
 {"hardwareProperties":{"platform":"iOS","deviceType":"iPhone","udid":"Y"},
  "deviceProperties":{"name":"Old","developerModeStatus":"disabled"},
  "connectionProperties":{"pairingState":"unpaired"}}]}}"#;
        let phones = parse_devices(json);
        assert_eq!(
            phones,
            vec![Phone {
                udid: "00008101-AAAA".into(),
                name: "Jo's iPhone".into(),
                developer_mode: true
            }]
        );
        assert_eq!(pick_phone(phones.clone(), None).unwrap().name, "Jo's iPhone");
        assert!(pick_phone(phones.clone(), Some("00008101-aaaa")).is_ok());
        assert!(pick_phone(phones, Some("nope")).is_err());
        assert!(pick_phone(Vec::new(), None).is_err());
        assert!(parse_devices("not json").is_empty());
    }
}
