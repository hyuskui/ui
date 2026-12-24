//! UIActivityViewController behind `crate::ui::share`, so a Share button opens the iOS share sheet.
//! Install it once at startup:
//!
//! ```ignore
//! crate::ui::share::init(crate::ios::share::ActivitySheet, cx);
//! ```
//!
//! The sheet is presented by a small Swift file, `HyuskuiShare.swift`, that your build.rs compiles
//! with swiftc and links. Rust opens it and polls for the answer on GPUI's thread; UIKit never
//! calls into Rust. On iPad the sheet is a popover: pass the Share button's bounds with
//! [`Share::anchor`] so it points there. See /docs/ios/share for the Swift file and the build.rs
//! lines.
#![cfg(target_os = "ios")]

use std::{
    ffi::{CStr, CString, c_char},
    ptr,
    time::Duration,
};

use gpui::{App, AsyncApp, Task};

use crate::ui::share::{Share, ShareError, ShareOutcome, Sharer};

unsafe extern "C" {
    fn hyuskui_share_open(
        text: *const c_char,
        url: *const c_char,
        subject: *const c_char,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> i32;
    fn hyuskui_share_take(id: i32) -> *mut c_char;
    fn hyuskui_share_free(text: *mut c_char);
}

const POLL: Duration = Duration::from_millis(100);

/// Shares through UIActivityViewController.
#[derive(Clone, Copy, Default)]
pub struct ActivitySheet;

impl Sharer for ActivitySheet {
    fn share(&self, item: Share, cx: &mut App) -> Task<Result<ShareOutcome, ShareError>> {
        let c = |s: &Option<gpui::SharedString>| s.as_ref().map(|s| CString::new(s.replace('\0', "")).unwrap_or_default());
        let (text, url, subject) = (c(&item.text), c(&item.url), c(&item.subject));
        let ptr_of = |s: &Option<CString>| s.as_ref().map_or(ptr::null(), |s| s.as_ptr());
        let anchor = item.anchor.unwrap_or_default();
        let id = unsafe {
            hyuskui_share_open(
                ptr_of(&text),
                ptr_of(&url),
                ptr_of(&subject),
                f64::from(anchor.origin.x.as_f32()),
                f64::from(anchor.origin.y.as_f32()),
                f64::from(anchor.size.width.as_f32()),
                f64::from(anchor.size.height.as_f32()),
            )
        };
        cx.spawn(async move |cx: &mut AsyncApp| {
            loop {
                let raw = unsafe { hyuskui_share_take(id) };
                if !raw.is_null() {
                    let answer = unsafe { CStr::from_ptr(raw) }.to_string_lossy().into_owned();
                    unsafe { hyuskui_share_free(raw) };
                    let (status, detail) = answer.split_once('\t').unwrap_or((answer.as_str(), ""));
                    return match status {
                        "shared" => Ok(ShareOutcome::Shared { to: (!detail.is_empty()).then(|| detail.to_string().into()) }),
                        "dismissed" => Ok(ShareOutcome::Dismissed),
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
