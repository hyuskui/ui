//! The Android Sharesheet behind `crate::ui::share`, so a Share button opens Android's share sheet
//! with `Intent.ACTION_SEND` and `Intent.createChooser`. Install it once at startup:
//!
//! ```ignore
//! crate::ui::share::init(crate::android::share::Sharesheet, cx);
//! ```
//!
//! A small Java class, `dev.hyuskui.share.HyuskuiShare`, opens the sheet on the UI thread. Rust
//! polls for the answer on GPUI's thread, so no Android callback ever runs Rust on a Java thread.
//! Android names the app that was picked but not a dismissal, which comes back as
//! [`ShareOutcome::Unknown`]. See /docs/android/share for the Java file.
#![cfg(target_os = "android")]

use std::time::Duration;

use gpui::{App, AsyncApp, Task};
use gpui_mobile::android::jni as host;
use jni::JValue;

use crate::ui::share::{Share, ShareError, ShareOutcome, Sharer};

const CLASS: &str = "dev.hyuskui.share.HyuskuiShare";
const POLL: Duration = Duration::from_millis(100);

/// Shares through the Android Sharesheet.
#[derive(Clone, Copy, Default)]
pub struct Sharesheet;

impl Sharer for Sharesheet {
    fn share(&self, item: Share, cx: &mut App) -> Task<Result<ShareOutcome, ShareError>> {
        let text = item.text.unwrap_or_default();
        let url = item.url.unwrap_or_default();
        let subject = item.subject.unwrap_or_default();
        let request = host::with_env(|env| {
            let activity = host::activity(env)?;
            let class = host::find_app_class(env, CLASS)?;
            let strings = [&text, &url, &subject]
                .iter()
                .map(|s| env.new_string(s.as_ref()))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            env.call_static_method(
                &class,
                jni::jni_str!("share"),
                jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I"),
                &[
                    JValue::Object(&activity),
                    JValue::Object(&strings[0]),
                    JValue::Object(&strings[1]),
                    JValue::Object(&strings[2]),
                ],
            )
            .and_then(|v| v.i())
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })
        });
        let id = match request {
            Ok(id) => id,
            Err(e) => {
                log::error!("Share: {e}. Is HyuskuiShare.java in the app?");
                return Task::ready(Err(ShareError::Unavailable("The share sheet isn't in this build.".into())));
            }
        };
        cx.spawn(async move |cx: &mut AsyncApp| {
            loop {
                let answer = host::with_env(|env| {
                    let class = host::find_app_class(env, CLASS)?;
                    let value = env
                        .call_static_method(&class, jni::jni_str!("take"), jni::jni_sig!("(I)Ljava/lang/String;"), &[
                            JValue::Int(id),
                        ])
                        .and_then(|v| v.l())
                        .map_err(|e| {
                            env.exception_clear();
                            e.to_string()
                        })?;
                    Ok((!value.is_null()).then(|| host::get_string(env, &value)))
                })
                .map_err(|e| ShareError::Failed(e.into()))?;
                if let Some(answer) = answer {
                    let (status, detail) = answer.split_once('\t').unwrap_or((answer.as_str(), ""));
                    return match status {
                        "shared" => Ok(ShareOutcome::Shared { to: (!detail.is_empty()).then(|| detail.to_string().into()) }),
                        "unknown" => Ok(ShareOutcome::Unknown),
                        _ => Err(ShareError::Failed(if detail.is_empty() {
                            "The share sheet couldn't open.".into()
                        } else {
                            detail.to_string().into()
                        })),
                    };
                }
                cx.background_executor().timer(POLL).await;
            }
        })
    }
}
