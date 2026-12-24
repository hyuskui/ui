//! The iOS Keychain and LocalAuthentication behind `crate::ui::secure_storage::Vault`. Install it
//! once at startup:
//!
//! ```ignore
//! crate::ui::secure_storage::init(crate::ios::keychain::Keychain::new(), cx);
//! ```
//!
//! Items are generic passwords (`kSecClassGenericPassword`) under a service named after the app's
//! bundle ID. By default they're readable only while the device is unlocked and never leave it
//! (`kSecAttrAccessibleWhenUnlockedThisDeviceOnly`): no iCloud Keychain, no migration to a new
//! phone. A protected item carries a `SecAccessControl` (`.biometryCurrentSet` or
//! `.userPresence`), so the Keychain itself withholds it until the Secure Enclave has seen the
//! match.
//!
//! The work lives in a small Swift file, `HyuskuiKeychain.swift`, that your build.rs compiles with
//! swiftc and links with Security and LocalAuthentication; Rust starts each request and polls for
//! the answer on GPUI's thread. Your Info.plist needs `NSFaceIDUsageDescription`. See
//! /docs/ios/keychain for the Swift file and the build.rs lines.
#![cfg(target_os = "ios")]

use std::{
    ffi::{CString, c_char},
    time::Duration,
};

use gpui::{App, AsyncApp, SharedString, Task};

use crate::ui::secure_storage::{Accessible, Availability, Biometry, Options, Policy, Protection, SecureError, Vault};

unsafe extern "C" {
    fn hyuskui_keychain_availability() -> i32;
    fn hyuskui_keychain_authenticate(reason: *const c_char, policy: i32) -> i32;
    fn hyuskui_keychain_set(key: *const c_char, bytes: *const u8, len: usize, protection: i32, accessible: i32) -> i32;
    fn hyuskui_keychain_get(key: *const c_char, reason: *const c_char) -> i32;
    fn hyuskui_keychain_contains(key: *const c_char) -> i32;
    fn hyuskui_keychain_delete(key: *const c_char) -> i32;
    fn hyuskui_keychain_take(id: i32, status: *mut i32, bytes: *mut *mut u8, len: *mut usize) -> bool;
    fn hyuskui_keychain_free(bytes: *mut u8, len: usize);
    fn hyuskui_keychain_forget(id: i32);
}

const POLL: Duration = Duration::from_millis(50);

/// Keeps secrets in the Keychain. Keys are the Keychain item's account name.
#[derive(Clone, Copy, Default)]
pub struct Keychain;

impl Keychain {
    pub fn new() -> Self {
        Self
    }
}

impl Vault for Keychain {
    fn availability(&self, _: &mut App) -> Availability {
        let code = unsafe { hyuskui_keychain_availability() };
        let biometry = match code % 10 {
            1 => Biometry::FaceId,
            2 => Biometry::TouchId,
            _ => Biometry::OpticId,
        };
        match code / 10 {
            1 => Availability::Ready(biometry),
            2 => Availability::NotEnrolled(biometry),
            3 => Availability::LockedOut(biometry),
            _ if code == 1 => Availability::PasscodeOnly,
            _ => Availability::None,
        }
    }

    fn authenticate(&self, reason: SharedString, policy: Policy, cx: &mut App) -> Task<Result<(), SecureError>> {
        let reason = c_string(&reason);
        let policy = match policy {
            Policy::Biometrics => 0,
            Policy::BiometricsOrPasscode => 1,
        };
        let id = unsafe { hyuskui_keychain_authenticate(reason.as_ptr(), policy) };
        let pending = Pending(id, false);
        cx.spawn(async move |cx: &mut AsyncApp| done(answer(pending, cx).await))
    }

    fn set(&self, key: SharedString, value: Vec<u8>, options: Options, cx: &mut App) -> Task<Result<(), SecureError>> {
        let key = c_string(&key);
        let protection = match options.protection {
            Protection::None => 0,
            Protection::Biometrics => 1,
            Protection::BiometricsOrPasscode => 2,
        };
        let accessible = match options.accessible {
            Accessible::WhenUnlocked => 0,
            Accessible::AfterFirstUnlock => 1,
        };
        // Swift copies the bytes before this returns.
        let id = unsafe { hyuskui_keychain_set(key.as_ptr(), value.as_ptr(), value.len(), protection, accessible) };
        wipe(value);
        let pending = Pending(id, false);
        cx.spawn(async move |cx: &mut AsyncApp| done(answer(pending, cx).await))
    }

    fn get(&self, key: SharedString, reason: SharedString, cx: &mut App) -> Task<Result<Option<Vec<u8>>, SecureError>> {
        let key = c_string(&key);
        let reason = c_string(&reason);
        let id = unsafe { hyuskui_keychain_get(key.as_ptr(), reason.as_ptr()) };
        let pending = Pending(id, false);
        cx.spawn(async move |cx: &mut AsyncApp| match answer(pending, cx).await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(None) => Ok(None),
            Err(Some(error)) => Err(error),
        })
    }

    fn contains(&self, key: SharedString, cx: &mut App) -> Task<Result<bool, SecureError>> {
        let key = c_string(&key);
        let id = unsafe { hyuskui_keychain_contains(key.as_ptr()) };
        let pending = Pending(id, false);
        cx.spawn(async move |cx: &mut AsyncApp| match answer(pending, cx).await {
            Ok(_) => Ok(true),
            Err(None) => Ok(false),
            Err(Some(error)) => Err(error),
        })
    }

    fn delete(&self, key: SharedString, cx: &mut App) -> Task<Result<(), SecureError>> {
        let key = c_string(&key);
        let id = unsafe { hyuskui_keychain_delete(key.as_ptr()) };
        let pending = Pending(id, false);
        cx.spawn(async move |cx: &mut AsyncApp| done(answer(pending, cx).await))
    }

    fn name(&self) -> &'static str {
        "the Keychain"
    }
}

fn c_string(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

fn wipe(mut bytes: Vec<u8>) {
    bytes.iter_mut().for_each(|b| unsafe { std::ptr::write_volatile(b, 0) });
}

/// Drops the Swift side's answer if the task waiting for it is dropped, so a secret nobody asked
/// for any more doesn't stay in memory. Made before the task is spawned, so a task dropped before
/// its first poll still forgets.
struct Pending(i32, bool);

impl Drop for Pending {
    fn drop(&mut self) {
        if !self.1 {
            unsafe { hyuskui_keychain_forget(self.0) }
        }
    }
}

/// Waits for request `id`'s answer. `Err(None)` is "nothing stored under that key".
async fn answer(mut pending: Pending, cx: &mut AsyncApp) -> Result<Vec<u8>, Option<SecureError>> {
    let id = pending.0;
    loop {
        let (mut status, mut bytes, mut len) = (0, std::ptr::null_mut(), 0);
        if unsafe { hyuskui_keychain_take(id, &mut status, &mut bytes, &mut len) } {
            pending.1 = true;
            let data = if bytes.is_null() {
                Vec::new()
            } else {
                let data = unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec();
                unsafe { hyuskui_keychain_free(bytes, len) };
                data
            };
            return match status {
                0 => Ok(data),
                1 => Err(None),
                code => Err(Some(error(code, data))),
            };
        }
        cx.background_executor().timer(POLL).await;
    }
}

/// For requests that answer with nothing: authenticate, set and delete.
fn done(result: Result<Vec<u8>, Option<SecureError>>) -> Result<(), SecureError> {
    match result {
        Ok(_) | Err(None) => Ok(()),
        Err(Some(error)) => Err(error),
    }
}

fn error(code: i32, detail: Vec<u8>) -> SecureError {
    match code {
        2 => SecureError::Cancelled,
        3 => SecureError::Failed,
        4 => SecureError::LockedOut,
        5 => SecureError::NotEnrolled,
        6 if detail.is_empty() => {
            SecureError::NotAvailable("Face ID and Touch ID aren't available on this device.".into())
        }
        7 => SecureError::PasscodeNotSet,
        8 => SecureError::Invalidated,
        _ => {
            let detail = String::from_utf8_lossy(&detail).into_owned();
            if code == 6 {
                SecureError::NotAvailable(detail.into())
            } else {
                SecureError::Storage(detail.into())
            }
        }
    }
}
