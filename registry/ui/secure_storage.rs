//! Secure storage and biometric authentication: one API over the iOS Keychain with
//! LocalAuthentication and the Android Keystore with BiometricPrompt, with a demo vault that
//! answers like a real one so lock screens can be built and previewed anywhere.
//!
//! Install a vault once at startup with [`init`]: `crate::ios::keychain::Keychain` on iOS,
//! `crate::android::keystore::Keystore` on Android. Until one is installed every call fails as
//! [`SecureError::NotAvailable`]: nothing is ever kept in plain memory or on disk by default.
//! Install a [`DemoVault`] explicitly for previews.
//!
//! ```ignore
//! use crate::ui::secure_storage::{self, Protection};
//!
//! secure_storage::set_string("wallet.seed", seed, Protection::Biometrics, cx).detach();
//! // Later: the system prompt shows, and the value only comes back after a match.
//! let seed = secure_storage::get_string("wallet.seed", "Unlock your wallet", cx);
//! ```
//!
//! An item stored with [`Protection::Biometrics`] or [`Protection::BiometricsOrPasscode`] is bound
//! to the authentication itself: the Keychain item's access control (iOS) or the Keystore key that
//! wraps it (Android) refuses to release the value until the Secure Enclave or the TEE has seen
//! the match. It is never "authenticate, then read": a jailbroken or hooked app that skips the
//! prompt still can't decrypt the item. [`authenticate`] alone only proves someone is at the device
//! right now; use it to gate a screen, never to guard a secret.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fmt,
    rc::Rc,
    time::Duration,
};

use gpui::{App, Global, SharedString, Task};

/// The kind of biometric sensor a device has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biometry {
    /// iPhone and iPad Pro.
    FaceId,
    /// iPhone SE, iPad and Macs.
    TouchId,
    /// Apple Vision Pro.
    OpticId,
    Fingerprint,
    Face,
    Iris,
    /// Android with more than one kind, or one it doesn't name.
    Biometrics,
}

impl Biometry {
    /// What to call it on a button: "Face ID", "Touch ID", "Fingerprint", "Face unlock"...
    pub fn label(self) -> &'static str {
        match self {
            Biometry::FaceId => "Face ID",
            Biometry::TouchId => "Touch ID",
            Biometry::OpticId => "Optic ID",
            Biometry::Fingerprint => "Fingerprint",
            Biometry::Face => "Face unlock",
            Biometry::Iris => "Iris",
            Biometry::Biometrics => "Biometrics",
        }
    }
}

/// What the device can authenticate with right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    /// Biometrics are set up and ready.
    Ready(Biometry),
    /// The sensor is there, but no face or finger is enrolled.
    NotEnrolled(Biometry),
    /// Too many failed attempts; the passcode unlocks biometrics again. iOS reports this ahead of
    /// time; Android only says so when a prompt is shown.
    LockedOut(Biometry),
    /// No biometric sensor (or none strong enough to guard keys), but a passcode, PIN or pattern
    /// is set.
    PasscodeOnly,
    /// No biometrics and no passcode: nothing can be protected.
    None,
}

impl Availability {
    pub fn biometry(self) -> Option<Biometry> {
        match self {
            Availability::Ready(b) | Availability::NotEnrolled(b) | Availability::LockedOut(b) => Some(b),
            Availability::PasscodeOnly | Availability::None => None,
        }
    }

    pub fn is_ready(self) -> bool {
        matches!(self, Availability::Ready(_))
    }
}

/// What it takes to read an item back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Protection {
    /// Readable whenever the app runs (see [`Accessible`]); still encrypted at rest by the device.
    #[default]
    None,
    /// A biometric match on the faces or fingers enrolled now. Enrolling another one invalidates
    /// the item for good, and so does removing one on iOS or removing them all on Android: iOS
    /// `.biometryCurrentSet`, Android `setInvalidatedByBiometricEnrollment(true)`. Reads then fail
    /// as [`SecureError::Invalidated`]. Use this for secrets someone with the passcode mustn't get.
    Biometrics,
    /// A biometric match or the device passcode. Survives enrollment changes. iOS
    /// `.userPresence`; Android `BIOMETRIC_STRONG | DEVICE_CREDENTIAL` (Android 11 and later).
    BiometricsOrPasscode,
}

/// When an item can be read, as iOS Keychain accessibility. Items never sync to iCloud or move
/// to a new device in a backup: every option is "this device only". On iOS this applies to
/// unprotected items; a protected item is always `WhenPasscodeSetThisDeviceOnly`, which iOS
/// deletes when the passcode is turned off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accessible {
    /// Only while the device is unlocked. iOS `kSecAttrAccessibleWhenUnlockedThisDeviceOnly`;
    /// Android `setUnlockedDeviceRequired(true)` on Android 9 and later.
    #[default]
    WhenUnlocked,
    /// From the first unlock after a restart until the next restart, so background work (a push,
    /// a background fetch) can read it while the screen is locked. iOS
    /// `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`; the Android Keystore's default.
    AfterFirstUnlock,
}

/// How [`authenticate`] may confirm the person.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Policy {
    /// Face ID, Touch ID or a strong (class 3) Android biometric, with no passcode fallback.
    #[default]
    Biometrics,
    /// A biometric, or the passcode, PIN or pattern when biometrics fail or aren't set up.
    BiometricsOrPasscode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SecureError {
    /// The person closed the prompt, tapped Cancel, or the system took it away (a call came in).
    Cancelled,
    /// The face or finger wasn't recognized, after the tries the system allows.
    Failed,
    /// Too many failed attempts. Unlock with the passcode to use biometrics again.
    LockedOut,
    /// Biometrics are on this device but nothing is enrolled.
    NotEnrolled,
    /// No passcode, PIN or pattern is set, so nothing can be protected.
    PasscodeNotSet,
    /// The item's key is gone for good: biometrics changed since it was stored, the passcode was
    /// removed, or the item was restored from a backup without its key. The value can't come
    /// back; the vault deletes it. Ask the person to sign in again and store it anew.
    Invalidated,
    /// This device or OS version can't do what was asked, or no vault is installed.
    NotAvailable(SharedString),
    /// The Keychain or the Keystore refused, with what it said.
    Storage(SharedString),
}

impl fmt::Display for SecureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SecureError::Cancelled => "Cancelled.",
            SecureError::Failed => "Not recognized. Try again.",
            SecureError::LockedOut => "Too many attempts. Unlock your device with its passcode, then try again.",
            SecureError::NotEnrolled => "Biometrics aren't set up on this device. Set them up in Settings.",
            SecureError::PasscodeNotSet => "Set a passcode on this device first.",
            SecureError::Invalidated => {
                "Biometrics changed on this device, so the saved item can't be unlocked. Sign in again to save it anew."
            }
            SecureError::NotAvailable(message) | SecureError::Storage(message) => message,
        })
    }
}

impl std::error::Error for SecureError {}

/// How an item is stored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub protection: Protection,
    pub accessible: Accessible,
}

impl From<Protection> for Options {
    fn from(protection: Protection) -> Self {
        Self {
            protection,
            accessible: Accessible::default(),
        }
    }
}

impl From<Accessible> for Options {
    fn from(accessible: Accessible) -> Self {
        Self {
            protection: Protection::None,
            accessible,
        }
    }
}

/// Where secrets live: the Keychain, the Android Keystore or the demo vault. Methods run on the
/// main thread and return tasks that finish there; the slow work runs off it.
pub trait Vault: 'static {
    /// What the device can authenticate with now. Quick: no prompt.
    fn availability(&self, cx: &mut App) -> Availability;

    /// Shows the system prompt with `reason` and finishes when it's dismissed.
    fn authenticate(&self, reason: SharedString, policy: Policy, cx: &mut App) -> Task<Result<(), SecureError>>;

    /// Stores `value` under `key`, replacing what was there. Doesn't prompt, whatever the
    /// protection: only reading a protected item does.
    fn set(&self, key: SharedString, value: Vec<u8>, options: Options, cx: &mut App) -> Task<Result<(), SecureError>>;

    /// The value under `key`, or None if nothing is stored. A protected item shows the system
    /// prompt with `reason` first.
    fn get(&self, key: SharedString, reason: SharedString, cx: &mut App) -> Task<Result<Option<Vec<u8>>, SecureError>>;

    /// Whether something is stored under `key`, without reading it or showing a prompt, so a
    /// lock screen knows whether to offer Unlock.
    fn contains(&self, key: SharedString, cx: &mut App) -> Task<Result<bool, SecureError>>;

    /// Removes `key`. Removing a missing key is not an error.
    fn delete(&self, key: SharedString, cx: &mut App) -> Task<Result<(), SecureError>>;

    /// What people call it, for messages: "the Keychain", "the Android Keystore".
    fn name(&self) -> &'static str {
        "the vault"
    }
}

struct Secure(Rc<dyn Vault>);

impl Global for Secure {}

/// Installs the vault the app keeps secrets in.
pub fn init(vault: impl Vault, cx: &mut App) {
    cx.set_global(Secure(Rc::new(vault)));
}

/// The installed vault. Without one, a vault that refuses everything, so a missing [`init`] can
/// never store a secret somewhere unsafe.
pub fn vault(cx: &mut App) -> Rc<dyn Vault> {
    if !cx.has_global::<Secure>() {
        cx.set_global(Secure(Rc::new(NoVault)));
    }
    cx.global::<Secure>().0.clone()
}

pub fn availability(cx: &mut App) -> Availability {
    vault(cx).availability(cx)
}

/// Asks the person to confirm it's them. This proves presence only; to guard a secret, store it
/// with a [`Protection`] so the key itself needs the match.
pub fn authenticate(reason: impl Into<SharedString>, policy: Policy, cx: &mut App) -> Task<Result<(), SecureError>> {
    vault(cx).authenticate(reason.into(), policy, cx)
}

pub fn set(
    key: impl Into<SharedString>,
    value: impl Into<Vec<u8>>,
    options: impl Into<Options>,
    cx: &mut App,
) -> Task<Result<(), SecureError>> {
    let (key, value) = (key.into(), value.into());
    if let Err(error) = check(&key) {
        return Task::ready(Err(error));
    }
    vault(cx).set(key, value, options.into(), cx)
}

pub fn set_string(
    key: impl Into<SharedString>,
    value: impl AsRef<str>,
    options: impl Into<Options>,
    cx: &mut App,
) -> Task<Result<(), SecureError>> {
    set(key, value.as_ref().as_bytes().to_vec(), options, cx)
}

/// Reads `key`. `reason` is shown in the prompt when the item is protected, such as "Unlock your
/// wallet"; Android shows it under the app's name.
pub fn get(
    key: impl Into<SharedString>,
    reason: impl Into<SharedString>,
    cx: &mut App,
) -> Task<Result<Option<Vec<u8>>, SecureError>> {
    let key = key.into();
    if let Err(error) = check(&key) {
        return Task::ready(Err(error));
    }
    vault(cx).get(key, reason.into(), cx)
}

pub fn get_string(
    key: impl Into<SharedString>,
    reason: impl Into<SharedString>,
    cx: &mut App,
) -> Task<Result<Option<String>, SecureError>> {
    let read = get(key, reason, cx);
    cx.foreground_executor().spawn(async move {
        match read.await? {
            Some(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| SecureError::Storage("The saved item isn't text.".into())),
            None => Ok(None),
        }
    })
}

pub fn contains(key: impl Into<SharedString>, cx: &mut App) -> Task<Result<bool, SecureError>> {
    let key = key.into();
    if let Err(error) = check(&key) {
        return Task::ready(Err(error));
    }
    vault(cx).contains(key, cx)
}

pub fn delete(key: impl Into<SharedString>, cx: &mut App) -> Task<Result<(), SecureError>> {
    let key = key.into();
    if let Err(error) = check(&key) {
        return Task::ready(Err(error));
    }
    vault(cx).delete(key, cx)
}

/// Keys are names, not data: an empty key or one with a NUL byte would collide on iOS, where the
/// Keychain takes C strings.
fn check(key: &str) -> Result<(), SecureError> {
    if key.is_empty() || key.contains('\0') {
        return Err(SecureError::Storage(
            "A key must be non-empty text without NUL bytes.".into(),
        ));
    }
    Ok(())
}

struct NoVault;

fn no_vault() -> SecureError {
    SecureError::NotAvailable("No secure storage is set up in this app.".into())
}

impl Vault for NoVault {
    fn availability(&self, _: &mut App) -> Availability {
        Availability::None
    }

    fn authenticate(&self, _: SharedString, _: Policy, _: &mut App) -> Task<Result<(), SecureError>> {
        Task::ready(Err(no_vault()))
    }

    fn set(&self, _: SharedString, _: Vec<u8>, _: Options, _: &mut App) -> Task<Result<(), SecureError>> {
        Task::ready(Err(no_vault()))
    }

    fn get(&self, _: SharedString, _: SharedString, _: &mut App) -> Task<Result<Option<Vec<u8>>, SecureError>> {
        Task::ready(Err(no_vault()))
    }

    fn contains(&self, _: SharedString, _: &mut App) -> Task<Result<bool, SecureError>> {
        Task::ready(Err(no_vault()))
    }

    fn delete(&self, _: SharedString, _: &mut App) -> Task<Result<(), SecureError>> {
        Task::ready(Err(no_vault()))
    }
}

/// What the [`DemoVault`]'s prompt does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DemoAnswer {
    #[default]
    Match,
    /// As if the face or finger wasn't recognized.
    NoMatch,
    /// As if the person tapped Cancel.
    Cancel,
    /// As if there had been too many failed attempts.
    LockedOut,
}

/// A vault in memory for previews and screens built away from a phone: values live in this
/// process only and vanish when it quits. Its prompt answers after a short wait with
/// [`DemoVault::set_answer`]. Clones share their state, so keep one to change the answer or
/// [`DemoVault::set_availability`] after installing it.
#[derive(Clone)]
pub struct DemoVault {
    items: Rc<RefCell<BTreeMap<SharedString, (Vec<u8>, Protection)>>>,
    answer: Rc<Cell<DemoAnswer>>,
    availability: Rc<Cell<Availability>>,
    delay: Duration,
}

impl Default for DemoVault {
    fn default() -> Self {
        Self::new()
    }
}

impl DemoVault {
    /// A device with `biometry` enrolled.
    pub fn new() -> Self {
        Self::with(Biometry::FaceId)
    }

    pub fn with(biometry: Biometry) -> Self {
        Self {
            items: Rc::default(),
            answer: Rc::default(),
            availability: Rc::new(Cell::new(Availability::Ready(biometry))),
            delay: Duration::from_millis(900),
        }
    }

    pub fn set_answer(&self, answer: DemoAnswer) {
        self.answer.set(answer);
    }

    pub fn answer(&self) -> DemoAnswer {
        self.answer.get()
    }

    /// Pretends biometrics were set up, removed or locked out. Moving from one enrolled set to
    /// another (Ready to NotEnrolled and back) invalidates items stored with
    /// [`Protection::Biometrics`], as on a phone.
    pub fn set_availability(&self, availability: Availability) {
        if self.availability.get().is_ready() && !availability.is_ready() {
            self.items
                .borrow_mut()
                .retain(|_, (_, protection)| *protection != Protection::Biometrics);
        }
        self.availability.set(availability);
    }

    fn prompt(&self, policy: Policy) -> Result<(), SecureError> {
        match self.availability.get() {
            Availability::None => return Err(SecureError::PasscodeNotSet),
            Availability::NotEnrolled(_) | Availability::PasscodeOnly if policy == Policy::Biometrics => {
                return Err(SecureError::NotEnrolled);
            }
            Availability::LockedOut(_) if policy == Policy::Biometrics => return Err(SecureError::LockedOut),
            // The passcode stands in when biometrics can't be used.
            Availability::NotEnrolled(_) | Availability::PasscodeOnly | Availability::LockedOut(_) => return Ok(()),
            Availability::Ready(_) => {}
        }
        match self.answer.get() {
            DemoAnswer::Match => Ok(()),
            DemoAnswer::NoMatch => Err(SecureError::Failed),
            DemoAnswer::Cancel => Err(SecureError::Cancelled),
            DemoAnswer::LockedOut => {
                if let Some(biometry) = self.availability.get().biometry() {
                    self.availability.set(Availability::LockedOut(biometry));
                }
                Err(SecureError::LockedOut)
            }
        }
    }

    fn after<T: 'static>(&self, delay: Duration, value: T, cx: &mut App) -> Task<T> {
        let timer = cx.background_executor().timer(delay);
        cx.foreground_executor().spawn(async move {
            timer.await;
            value
        })
    }
}

impl Vault for DemoVault {
    fn availability(&self, _: &mut App) -> Availability {
        self.availability.get()
    }

    fn authenticate(&self, _: SharedString, policy: Policy, cx: &mut App) -> Task<Result<(), SecureError>> {
        let result = self.prompt(policy);
        self.after(self.delay, result, cx)
    }

    fn set(&self, key: SharedString, value: Vec<u8>, options: Options, _: &mut App) -> Task<Result<(), SecureError>> {
        let availability = self.availability.get();
        let refused = match options.protection {
            Protection::None => None,
            _ if availability == Availability::None => Some(SecureError::PasscodeNotSet),
            Protection::Biometrics
                if matches!(availability, Availability::NotEnrolled(_) | Availability::PasscodeOnly) =>
            {
                Some(SecureError::NotEnrolled)
            }
            _ => None,
        };
        if let Some(error) = refused {
            return Task::ready(Err(error));
        }
        self.items.borrow_mut().insert(key, (value, options.protection));
        Task::ready(Ok(()))
    }

    fn get(&self, key: SharedString, _: SharedString, cx: &mut App) -> Task<Result<Option<Vec<u8>>, SecureError>> {
        let Some((value, protection)) = self.items.borrow().get(&key).cloned() else {
            return Task::ready(Ok(None));
        };
        let policy = match protection {
            Protection::None => return Task::ready(Ok(Some(value))),
            Protection::Biometrics => Policy::Biometrics,
            Protection::BiometricsOrPasscode => Policy::BiometricsOrPasscode,
        };
        let result = self.prompt(policy).map(|()| Some(value));
        self.after(self.delay, result, cx)
    }

    fn contains(&self, key: SharedString, _: &mut App) -> Task<Result<bool, SecureError>> {
        Task::ready(Ok(self.items.borrow().contains_key(&key)))
    }

    fn delete(&self, key: SharedString, _: &mut App) -> Task<Result<(), SecureError>> {
        self.items.borrow_mut().remove(&key);
        Task::ready(Ok(()))
    }

    fn name(&self) -> &'static str {
        "the demo vault"
    }
}
