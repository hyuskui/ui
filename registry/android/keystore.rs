//! The Android Keystore and BiometricPrompt behind `crate::ui::secure_storage::Vault`. Install it
//! once at startup:
//!
//! ```ignore
//! crate::ui::secure_storage::init(crate::android::keystore::Keystore::new(), cx);
//! ```
//!
//! Values are encrypted with AES-256-GCM under keys that never leave the Keystore (StrongBox when
//! the phone has one, otherwise the TEE) and written to the app's no-backup files. A protected
//! item has its own key pair that needs a biometric match (or the screen lock) for every use, so
//! the Keystore itself refuses to unwrap the value until BiometricPrompt has seen the match.
//!
//! The work lives in two Java classes in `dev.hyuskui.secure` that your Gradle app compiles with
//! `androidx.biometric:biometric`; Rust starts each request through JNI and polls for the answer
//! on GPUI's thread. Declare `HyuskuiSecurePrompt` in the manifest. See /docs/android/keystore for
//! the Java files, the Gradle and manifest lines and the R8 rule.
#![cfg(target_os = "android")]

use std::time::Duration;

use gpui::{App, AsyncApp, SharedString, Task};
use gpui_mobile::android::jni as host;
use jni::JValue;
use jni::objects::{JByteArray, JValueOwned};
use jni::signature::MethodSignature;
use jni::strings::JNIStr;

use crate::ui::secure_storage::{Accessible, Availability, Biometry, Options, Policy, Protection, SecureError, Vault};

const CLASS: &str = "dev.hyuskui.secure.HyuskuiSecure";
const POLL: Duration = Duration::from_millis(50);

/// Keeps secrets with the Android Keystore. `title` heads BiometricPrompt; the reason passed to
/// each read goes under it.
#[derive(Clone)]
pub struct Keystore {
    title: SharedString,
}

impl Default for Keystore {
    fn default() -> Self {
        Self::new()
    }
}

impl Keystore {
    pub fn new() -> Self {
        Self {
            title: "Verify it's you".into(),
        }
    }

    /// The prompt's title, such as "Unlock Wallet". Defaults to "Verify it's you".
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }
}

enum Arg<'a> {
    Str(&'a str),
    Bytes(&'a [u8]),
    Int(i32),
}

/// Calls a static method of the Java helper with the Activity first, then `args`.
fn call<T>(
    name: &JNIStr,
    signature: &MethodSignature,
    args: &[Arg],
    read: impl FnOnce(&mut jni::Env, JValueOwned) -> Result<T, String>,
) -> Result<T, String> {
    host::with_env(|env| {
        env.with_local_frame(16, |env| -> jni::errors::Result<Result<T, String>> {
            Ok((|| {
                let class = host::find_app_class(env, CLASS)?;
                let activity = host::activity(env)?;
                let mut objects = Vec::new();
                for arg in args {
                    match arg {
                        Arg::Str(s) => objects.push(env.new_string(*s).map_err(|e| e.to_string())?.into()),
                        Arg::Bytes(b) => objects.push(env.byte_array_from_slice(b).map_err(|e| e.to_string())?.into()),
                        Arg::Int(_) => {}
                    }
                }
                let mut values = vec![JValue::Object(&activity)];
                let mut next = objects.iter();
                for arg in args {
                    match arg {
                        Arg::Int(i) => values.push(JValue::Int(*i)),
                        _ => values.push(JValue::Object(next.next().unwrap())),
                    }
                }
                let value = env.call_static_method(&class, name, signature, &values).map_err(|e| {
                    env.exception_clear();
                    e.to_string()
                })?;
                read(env, value)
            })())
        })
        .map_err(|e| e.to_string())?
    })
}

fn missing(e: String) -> SecureError {
    log::error!("Keystore: {e}");
    SecureError::NotAvailable("Secure storage isn't in this build. Add the Java helper and androidx.biometric.".into())
}

/// Starts a request and returns its id.
fn start(name: &JNIStr, signature: &MethodSignature, args: &[Arg]) -> Result<i32, SecureError> {
    call(name, signature, args, |_, v| v.i().map_err(|e| e.to_string())).map_err(missing)
}

impl Vault for Keystore {
    fn availability(&self, _: &mut App) -> Availability {
        let code = call(
            jni::jni_str!("availability"),
            &jni::jni_sig!("(Landroid/app/Activity;)I"),
            &[],
            |_, v| v.i().map_err(|e| e.to_string()),
        )
        .unwrap_or_else(|e| {
            log::error!("Keystore: {e}");
            0
        });
        let biometry = match code % 10 {
            1 => Biometry::Fingerprint,
            2 => Biometry::Face,
            3 => Biometry::Iris,
            _ => Biometry::Biometrics,
        };
        match code / 10 {
            1 => Availability::Ready(biometry),
            2 => Availability::NotEnrolled(biometry),
            _ if code == 1 => Availability::PasscodeOnly,
            _ => Availability::None,
        }
    }

    fn authenticate(&self, reason: SharedString, policy: Policy, cx: &mut App) -> Task<Result<(), SecureError>> {
        let policy = match policy {
            Policy::Biometrics => 0,
            Policy::BiometricsOrPasscode => 1,
        };
        let id = start(
            jni::jni_str!("authenticate"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;I)I"),
            &[Arg::Str(&self.title), Arg::Str(&reason), Arg::Int(policy)],
        );
        let pending = id.map(|id| Pending(id, false));
        cx.spawn(async move |cx: &mut AsyncApp| done(answer(pending?, cx).await))
    }

    fn set(
        &self,
        key: SharedString,
        mut value: Vec<u8>,
        options: Options,
        cx: &mut App,
    ) -> Task<Result<(), SecureError>> {
        let protection = match options.protection {
            Protection::None => 0,
            Protection::Biometrics => 1,
            Protection::BiometricsOrPasscode => 2,
        };
        let accessible = match options.accessible {
            Accessible::WhenUnlocked => 0,
            Accessible::AfterFirstUnlock => 1,
        };
        let id = start(
            jni::jni_str!("set"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;[BII)I"),
            &[
                Arg::Str(&key),
                Arg::Bytes(&value),
                Arg::Int(protection),
                Arg::Int(accessible),
            ],
        );
        // Java has its own copy now, which it wipes once stored.
        value.iter_mut().for_each(|b| unsafe { std::ptr::write_volatile(b, 0) });
        let pending = id.map(|id| Pending(id, false));
        cx.spawn(async move |cx: &mut AsyncApp| done(answer(pending?, cx).await))
    }

    fn get(&self, key: SharedString, reason: SharedString, cx: &mut App) -> Task<Result<Option<Vec<u8>>, SecureError>> {
        let id = start(
            jni::jni_str!("get"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I"),
            &[Arg::Str(&key), Arg::Str(&self.title), Arg::Str(&reason)],
        );
        let pending = id.map(|id| Pending(id, false));
        cx.spawn(async move |cx: &mut AsyncApp| match answer(pending?, cx).await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(None) => Ok(None),
            Err(Some(error)) => Err(error),
        })
    }

    fn contains(&self, key: SharedString, cx: &mut App) -> Task<Result<bool, SecureError>> {
        let id = start(
            jni::jni_str!("contains"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)I"),
            &[Arg::Str(&key)],
        );
        let pending = id.map(|id| Pending(id, false));
        cx.spawn(async move |cx: &mut AsyncApp| match answer(pending?, cx).await {
            Ok(_) => Ok(true),
            Err(None) => Ok(false),
            Err(Some(error)) => Err(error),
        })
    }

    fn delete(&self, key: SharedString, cx: &mut App) -> Task<Result<(), SecureError>> {
        let id = start(
            jni::jni_str!("delete"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)I"),
            &[Arg::Str(&key)],
        );
        let pending = id.map(|id| Pending(id, false));
        cx.spawn(async move |cx: &mut AsyncApp| done(answer(pending?, cx).await))
    }

    fn name(&self) -> &'static str {
        "the Android Keystore"
    }
}

/// Drops the Java side's answer if the task waiting for it is dropped, so a secret nobody asked
/// for any more doesn't stay in memory. Made before the task is spawned, so a task dropped before
/// its first poll still forgets.
struct Pending(i32, bool);

impl Drop for Pending {
    fn drop(&mut self) {
        if !self.1 {
            let id = self.0;
            let _ = host::with_env(|env| {
                env.with_local_frame(4, |env| -> jni::errors::Result<Result<(), String>> {
                    Ok((|| {
                        let class = host::find_app_class(env, CLASS)?;
                        env.call_static_method(
                            &class,
                            jni::jni_str!("forget"),
                            jni::jni_sig!("(I)V"),
                            &[JValue::Int(id)],
                        )
                        .map(drop)
                        .map_err(|e| {
                            env.exception_clear();
                            e.to_string()
                        })
                    })())
                })
                .map_err(|e| e.to_string())?
            });
        }
    }
}

fn take(id: i32) -> Result<Option<Vec<u8>>, String> {
    host::with_env(|env| {
        env.with_local_frame(4, |env| -> jni::errors::Result<Result<Option<Vec<u8>>, String>> {
            Ok((|| {
                let class = host::find_app_class(env, CLASS)?;
                let value = env
                    .call_static_method(
                        &class,
                        jni::jni_str!("take"),
                        jni::jni_sig!("(I)[B"),
                        &[JValue::Int(id)],
                    )
                    .and_then(|v| v.l())
                    .map_err(|e| {
                        env.exception_clear();
                        e.to_string()
                    })?;
                if value.is_null() {
                    return Ok(None);
                }
                let array = unsafe { JByteArray::from_raw(env, value.into_raw()) };
                let bytes = env.convert_byte_array(&array).map_err(|e| e.to_string())?;
                // Java hands the array over; don't leave the secret in it for the garbage collector.
                let _ = array.set_region(env, 0, &vec![0; bytes.len()]);
                Ok(Some(bytes))
            })())
        })
        .map_err(|e| e.to_string())?
    })
}

/// Waits for request `id`'s answer. `Err(None)` is "nothing stored under that key".
async fn answer(mut pending: Pending, cx: &mut AsyncApp) -> Result<Vec<u8>, Option<SecureError>> {
    let id = pending.0;
    loop {
        let taken = take(id).map_err(|e| Some(SecureError::Storage(e.into())))?;
        if let Some(mut bytes) = taken {
            pending.1 = true;
            let status = bytes.first().copied().unwrap_or(9);
            let data = bytes.get(1..).unwrap_or_default().to_vec();
            bytes.iter_mut().for_each(|b| unsafe { std::ptr::write_volatile(b, 0) });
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

fn error(code: u8, detail: Vec<u8>) -> SecureError {
    let detail = String::from_utf8_lossy(&detail).into_owned();
    match code {
        2 => SecureError::Cancelled,
        3 => SecureError::Failed,
        4 => SecureError::LockedOut,
        5 => SecureError::NotEnrolled,
        6 => SecureError::NotAvailable(if detail.is_empty() {
            "This phone can't do that. Protecting with the screen lock needs Android 11 or later.".into()
        } else {
            detail.into()
        }),
        7 => SecureError::PasscodeNotSet,
        8 => SecureError::Invalidated,
        _ => {
            log::warn!("Keystore: {detail}");
            SecureError::Storage(detail.into())
        }
    }
}
