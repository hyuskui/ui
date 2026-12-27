//! Core NFC behind `crate::ui::nfc`: iOS shows its own "Ready to Scan" sheet, and the first tag
//! that comes near is read or written. Install it once at startup:
//!
//! ```ignore
//! crate::ui::nfc::init(crate::ios::nfc::CoreNfc, cx);
//! ```
//!
//! The reader session is in a small Swift file, `HyuskuiNfc.swift`, that your build.rs compiles
//! with swiftc and links with CoreNFC. A real iPhone also needs `NFCReaderUsageDescription` in
//! Info.plist and the `com.apple.developer.nfc.readersession.formats` entitlement with `TAG`,
//! from the Near Field Communication Tag Reading capability on your App ID. The Simulator has no
//! NFC. See /docs/components/nfc.
#![cfg(target_os = "ios")]

use std::sync::{
    Mutex,
    atomic::{AtomicI32, Ordering},
};

use futures::channel::oneshot;
use gpui::{App, Task};

use crate::ui::nfc::{Availability, Message, Nfc, NfcError, Tag, TagInfo};

type Completion = extern "C" fn(i32, i32, isize, bool, *const u8, usize);

unsafe extern "C" {
    fn hyuskui_nfc_available() -> bool;
    fn hyuskui_nfc_start(id: i32, message: *const u8, count: usize, completion: Completion);
    fn hyuskui_nfc_cancel();
}

/// What Swift answered. `data` is the tag's message after a read, or the reason it failed.
struct Answer {
    status: i32,
    capacity: Option<usize>,
    writable: bool,
    data: Vec<u8>,
}

/// The request waiting for Swift. There is one scanning sheet, so there is one of these.
static PENDING: Mutex<Option<(i32, oneshot::Sender<Answer>)>> = Mutex::new(None);
static NEXT: AtomicI32 = AtomicI32::new(1);

extern "C" fn completed(id: i32, status: i32, capacity: isize, writable: bool, data: *const u8, len: usize) {
    let data = if data.is_null() {
        Vec::new()
    } else {
        // Swift keeps the bytes alive for the length of this call.
        unsafe { std::slice::from_raw_parts(data, len) }.to_vec()
    };
    let mut pending = PENDING.lock().unwrap();
    // An answer for a request that was replaced is for nobody.
    if pending.as_ref().is_some_and(|(waiting, _)| *waiting == id)
        && let Some((_, sender)) = pending.take()
    {
        let _ = sender.send(Answer {
            status,
            capacity: usize::try_from(capacity).ok(),
            writable,
            data,
        });
    }
}

/// Reads and writes tags with `NFCNDEFReaderSession`.
#[derive(Clone, Copy, Default)]
pub struct CoreNfc;

impl Nfc for CoreNfc {
    fn availability(&self, _cx: &mut App) -> Availability {
        if unsafe { hyuskui_nfc_available() } {
            Availability::Ready
        } else {
            Availability::Unsupported
        }
    }

    fn read(&self, cx: &mut App) -> Task<Result<Tag, NfcError>> {
        start(None, cx)
    }

    fn write(&self, message: Message, cx: &mut App) -> Task<Result<Tag, NfcError>> {
        start(Some(message), cx)
    }

    fn cancel(&self, _cx: &mut App) {
        unsafe { hyuskui_nfc_cancel() }
    }
}

/// Reads, or writes `message`.
fn start(message: Option<Message>, cx: &mut App) -> Task<Result<Tag, NfcError>> {
    let bytes = match message.as_ref().map(Message::to_ndef).transpose() {
        Ok(bytes) => bytes,
        Err(error) => return Task::ready(Err(error)),
    };
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (sender, answer) = oneshot::channel();
    // Replacing a waiting sender drops it, which cancels that task.
    *PENDING.lock().unwrap() = Some((id, sender));
    let (pointer, count) = bytes.as_ref().map_or((std::ptr::null(), 0), |b| (b.as_ptr(), b.len()));
    // The lock is released: Swift may answer before this returns.
    unsafe { hyuskui_nfc_start(id, pointer, count, completed) };
    let needed = count;
    cx.spawn(async move |_| {
        let answer = answer.await.map_err(|_| NfcError::Cancelled)?;
        // The numbers are `Status` in HyuskuiNfc.swift.
        Err(match answer.status {
            0 => {
                let message = match message {
                    Some(written) => written,
                    None => Message::from_ndef(&answer.data)?,
                };
                // Core NFC's NDEF session doesn't name the chip.
                let info = TagInfo {
                    kind: None,
                    capacity: answer.capacity,
                    writable: answer.writable,
                };
                return Ok(Tag { message, info });
            }
            1 => NfcError::Unsupported,
            2 => NfcError::Cancelled,
            3 => NfcError::Timeout,
            4 => NfcError::Lost,
            5 => NfcError::NotNdef,
            6 => NfcError::ReadOnly,
            7 => NfcError::TooLarge {
                needed,
                capacity: answer.capacity.unwrap_or(0),
            },
            _ => NfcError::Failed(String::from_utf8_lossy(&answer.data).into_owned().into()),
        })
    })
}
