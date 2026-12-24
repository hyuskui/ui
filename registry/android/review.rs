//! The Google Play In-App Review API behind `crate::ui::review`. Install it once at startup:
//!
//! ```ignore
//! crate::ui::review::init(crate::android::review::PlayReview, cx);
//! ```
//!
//! A small Java class, `dev.hyuskui.review.HyuskuiReview`, runs `requestReviewFlow` and
//! `launchReviewFlow` with `com.google.android.play:review:2.0.2`; Rust polls for the end of the
//! flow on GPUI's thread. Play shows the card only within its quota, and only to an app it
//! installed: a sideloaded or emulator build finishes the flow with nothing on screen, or reports
//! the Play Store missing. See /docs/android/review.
#![cfg(target_os = "android")]

use std::time::Duration;

use gpui::{App, AsyncApp, Task};
use gpui_mobile::android::jni as host;
use jni::JValue;

use crate::ui::review::{ReviewError, Reviewer};

const CLASS: &str = "dev.hyuskui.review.HyuskuiReview";
const POLL: Duration = Duration::from_millis(100);

/// Asks Google Play for its in-app review card.
#[derive(Clone, Copy, Default)]
pub struct PlayReview;

impl Reviewer for PlayReview {
    fn request_review(&self, cx: &mut App) -> Task<Result<(), ReviewError>> {
        let request = host::with_env(|env| {
            let activity = host::activity(env)?;
            let class = host::find_app_class(env, CLASS)?;
            env.call_static_method(
                &class,
                jni::jni_str!("request"),
                jni::jni_sig!("(Landroid/app/Activity;)I"),
                &[JValue::Object(&activity)],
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
                log::error!("Review: {e}. Is HyuskuiReview.java and play:review in the app?");
                return Task::ready(Err(ReviewError::Unavailable("In-app review isn't in this build.".into())));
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
                .map_err(|e| ReviewError::Failed(e.into()))?;
                if let Some(answer) = answer {
                    let mut parts = answer.splitn(3, '\t');
                    return match (parts.next(), parts.next(), parts.next()) {
                        (Some("ok"), _, _) => Ok(()),
                        // ReviewErrorCode.PLAY_STORE_NOT_FOUND
                        (_, Some("-1"), _) => {
                            Err(ReviewError::Unavailable("The Play Store isn't on this device.".into()))
                        }
                        (_, code, detail) => {
                            log::warn!("Review flow answered {code:?}: {detail:?}");
                            Err(ReviewError::Failed("Google Play couldn't start the review.".into()))
                        }
                    };
                }
                cx.background_executor().timer(POLL).await;
            }
        })
    }
}
