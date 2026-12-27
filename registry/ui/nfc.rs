//! NFC: read and write NDEF tags (a link, some text, or a link that opens your app when the tag is
//! tapped) through Core NFC on iOS and Android's NfcAdapter.
//!
//! Install a backend once at startup with [`init`], then read or write from anywhere:
//!
//! ```ignore
//! crate::ui::nfc::init(crate::ios::nfc::CoreNfc, cx); // or crate::android::nfc::NfcAdapter
//!
//! // Read the next tag that comes near.
//! let read = crate::ui::nfc::read(cx);
//! cx.spawn(async move |cx| match read.await {
//!     Ok(tag) => println!("{:?}", tag.message.link_value()),
//!     Err(NfcError::Cancelled) => {}
//!     Err(e) => println!("{e}"),
//! })
//! .detach();
//! ```
//!
//! Or write one. One session runs at a time, so a write started while a read waits cancels it.
//!
//! ```ignore
//! // A tag that opens the app on /p/42 when tapped, even when the app is closed.
//! let message = Message::app_link("https://example.com/p/42", Some("com.example.app"));
//! crate::ui::nfc::write(message, cx).detach();
//! ```
//!
//! Opening the app on tap needs no code here: the tag holds the app's Universal Link (iOS) or App
//! Link (Android), the system opens the app with it, and `crate::ui::deep_links::on_open_url`
//! receives it like any other link. [`Message::app_link`] adds Android's app record, so Android
//! opens your app (or its Play Store page) even where the link isn't verified. See
//! /docs/components/nfc for the entitlement, Info.plist and manifest lines.
//!
//! Until a backend is installed, [`availability`] is [`Availability::Unsupported`] and every read
//! or write fails with [`NfcError::Unsupported`], so desktop and web builds can call the same
//! functions. [`DemoNfc`] stands in for a phone and a tag in previews. Tag contents are input from anyone who can reach the tag with a phone: route links
//! through a `deep_links::Router` and never let a tag do more than show a screen.

use std::{
    cell::{Cell, RefCell},
    fmt,
    future::{self, Future},
    rc::Rc,
    task::{Poll, Waker},
    time::Duration,
};

use gpui::{App, Global, SharedString, Task};

/// Whether this device can read tags right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    /// No NFC hardware, or no backend installed (desktop and web).
    Unsupported,
    /// Android with NFC turned off in Settings. [`open_settings`] goes there.
    Off,
    Ready,
}

/// Why a read or write didn't finish.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NfcError {
    /// No NFC hardware, or no backend installed.
    Unsupported,
    /// NFC is turned off (Android).
    Off,
    /// The person dismissed the scanning sheet, or [`cancel`] was called.
    Cancelled,
    /// No tag came near before the session timed out (iOS ends a session after 60 seconds).
    Timeout,
    /// The tag was moved away before the read or write finished.
    Lost,
    /// The tag doesn't hold NDEF and can't be formatted for it, such as a payment or transit card.
    NotNdef,
    /// The tag is locked against writing.
    ReadOnly,
    /// The message needs more bytes than the tag holds.
    TooLarge { needed: usize, capacity: usize },
    /// The tag holds bytes that aren't a valid NDEF message.
    Invalid,
    /// Anything else the platform reported, in its own words.
    Failed(SharedString),
}

impl fmt::Display for NfcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NfcError::Unsupported => f.write_str("This device can't read NFC tags"),
            NfcError::Off => f.write_str("NFC is off"),
            NfcError::Cancelled => f.write_str("Cancelled"),
            NfcError::Timeout => f.write_str("No tag was found in time"),
            NfcError::Lost => f.write_str("The tag moved away too soon. Hold it still and try again"),
            NfcError::NotNdef => f.write_str("This tag can't hold a link or text"),
            NfcError::ReadOnly => f.write_str("This tag is locked"),
            NfcError::TooLarge { needed, capacity } => {
                write!(f, "This needs {needed} bytes, but the tag holds {capacity}")
            }
            NfcError::Invalid => f.write_str("This tag's contents can't be read"),
            NfcError::Failed(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for NfcError {}

/// One NDEF record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    /// A URI record: a web link, a Universal or App Link, or a custom scheme.
    Link(String),
    /// A text record, with its IETF language code (such as "en").
    Text { text: String, lang: String },
    /// Android's app record: the package to open when the tag is tapped.
    App(String),
    /// A MIME record, such as `text/vcard`.
    Mime { kind: String, data: Vec<u8> },
    /// Any other record, as stored.
    Other {
        tnf: u8,
        kind: Vec<u8>,
        id: Vec<u8>,
        payload: Vec<u8>,
    },
}

/// An NDEF message: the records a tag holds, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub records: Vec<Record>,
}

impl Message {
    /// A message with one link.
    pub fn link(url: impl Into<String>) -> Self {
        Message {
            records: vec![Record::Link(url.into())],
        }
    }

    /// A message with one English text record.
    pub fn text(text: impl Into<String>) -> Self {
        Message {
            records: vec![Record::Text {
                text: text.into(),
                lang: "en".into(),
            }],
        }
    }

    /// A link that opens your app when the tag is tapped: `url` should be one of the app's
    /// Universal Links (iOS) and App Links (Android). With `android_package`, Android's app record
    /// follows it, so Android opens the app even where the link isn't verified, and the app's Play
    /// Store page where it isn't installed.
    pub fn app_link(url: impl Into<String>, android_package: Option<&str>) -> Self {
        let mut records = vec![Record::Link(url.into())];
        if let Some(package) = android_package {
            records.push(Record::App(package.into()));
        }
        Message { records }
    }

    /// Adds a record at the end.
    pub fn with(mut self, record: Record) -> Self {
        self.records.push(record);
        self
    }

    /// The first link, if any.
    pub fn link_value(&self) -> Option<&str> {
        self.records.iter().find_map(|record| match record {
            Record::Link(url) => Some(url.as_str()),
            _ => None,
        })
    }

    /// The first text, if any.
    pub fn text_value(&self) -> Option<&str> {
        self.records.iter().find_map(|record| match record {
            Record::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
    }

    /// The Android package in the app record, if any.
    pub fn app(&self) -> Option<&str> {
        self.records.iter().find_map(|record| match record {
            Record::App(package) => Some(package.as_str()),
            _ => None,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// The bytes this message takes on a tag, to compare with [`TagInfo::capacity`]. Fails like
    /// [`Message::to_ndef`].
    pub fn size(&self) -> Result<usize, NfcError> {
        self.to_ndef().map(|bytes| bytes.len())
    }

    /// The message as NDEF bytes, which the backends hand to the platform. Fails with
    /// [`NfcError::Invalid`] for what NDEF can't hold: a type or id over 255 bytes, a language code
    /// that isn't ASCII or is over 63 bytes, or a [`Record::Other`] whose TNF and type don't agree.
    pub fn to_ndef(&self) -> Result<Vec<u8>, NfcError> {
        if self.records.is_empty() {
            // An empty record: what Android writes for an empty message.
            return Ok(vec![0xD0, 0x00, 0x00]);
        }
        let mut out = Vec::new();
        let last = self.records.len() - 1;
        for (i, record) in self.records.iter().enumerate() {
            if let Record::Text { lang, .. } = record {
                // RFC 5646 codes are ASCII, and the status byte leaves six bits for the length.
                if lang.len() > 63 || !lang.is_ascii() {
                    return Err(NfcError::Invalid);
                }
            }
            let (tnf, kind, id, payload) = record.parts();
            let empty = kind.is_empty() && id.is_empty() && payload.is_empty();
            // TNF 6 only continues a chunked record, 7 is reserved, and an empty record (0) holds
            // nothing: none of them can stand as a record of their own.
            // Well-known, MIME, absolute URI and external records need a type; unknown (5) has none.
            let typed = (1..=4).contains(&tnf);
            if tnf > 5 || (tnf == 0 && !empty) || (typed && kind.is_empty()) || (tnf == 5 && !kind.is_empty()) {
                return Err(NfcError::Invalid);
            }
            if kind.len() > 255 || id.len() > 255 || payload.len() > u32::MAX as usize {
                return Err(NfcError::Invalid);
            }
            let short = payload.len() < 256;
            let mut header = tnf & 0x07;
            if i == 0 {
                header |= 0x80;
            }
            if i == last {
                header |= 0x40;
            }
            if short {
                header |= 0x10;
            }
            if !id.is_empty() {
                header |= 0x08;
            }
            out.push(header);
            out.push(kind.len() as u8);
            if short {
                out.push(payload.len() as u8);
            } else {
                out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
            }
            if !id.is_empty() {
                out.push(id.len() as u8);
            }
            out.extend_from_slice(&kind);
            out.extend_from_slice(&id);
            out.extend_from_slice(&payload);
        }
        Ok(out)
    }

    /// Reads NDEF bytes from a tag. Fails with [`NfcError::Invalid`] on anything malformed.
    pub fn from_ndef(bytes: &[u8]) -> Result<Self, NfcError> {
        let mut records = Vec::new();
        let mut at = 0;
        // A chunked record's parts, joined as they arrive: (tnf, type, id, payload).
        let mut chunk: Option<(u8, Vec<u8>, Vec<u8>, Vec<u8>)> = None;
        let take = |at: &mut usize, n: usize| -> Result<&[u8], NfcError> {
            let end = at
                .checked_add(n)
                .filter(|end| *end <= bytes.len())
                .ok_or(NfcError::Invalid)?;
            let slice = &bytes[*at..end];
            *at = end;
            Ok(slice)
        };
        loop {
            let header = *take(&mut at, 1)?.first().ok_or(NfcError::Invalid)?;
            let (end, chunked, short, has_id, tnf) = (
                header & 0x40 != 0,
                header & 0x20 != 0,
                header & 0x10 != 0,
                header & 0x08 != 0,
                header & 0x07,
            );
            let kind_len = take(&mut at, 1)?[0] as usize;
            let payload_len = if short {
                take(&mut at, 1)?[0] as usize
            } else {
                let b = take(&mut at, 4)?;
                u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize
            };
            let id_len = if has_id { take(&mut at, 1)?[0] as usize } else { 0 };
            let kind = take(&mut at, kind_len)?.to_vec();
            let id = take(&mut at, id_len)?.to_vec();
            let payload = take(&mut at, payload_len)?.to_vec();
            match chunk.take() {
                // TNF 6 continues the chunked record.
                Some(mut parts) if tnf == 6 => {
                    parts.3.extend_from_slice(&payload);
                    if chunked {
                        chunk = Some(parts);
                    } else {
                        let (tnf, kind, id, payload) = parts;
                        records.push(Record::from_parts(tnf, kind, id, payload));
                    }
                }
                Some(_) => return Err(NfcError::Invalid),
                None if tnf == 6 => return Err(NfcError::Invalid),
                None if chunked => chunk = Some((tnf, kind, id, payload)),
                None if tnf == 0 => {} // An empty record holds nothing.
                None => records.push(Record::from_parts(tnf, kind, id, payload)),
            }
            if end {
                break;
            }
        }
        if chunk.is_some() || at != bytes.len() {
            return Err(NfcError::Invalid);
        }
        Ok(Message { records })
    }
}

/// URI record prefixes, by their code (NFC Forum URI RTD).
const URI_PREFIXES: [&str; 36] = [
    "",
    "http://www.",
    "https://www.",
    "http://",
    "https://",
    "tel:",
    "mailto:",
    "ftp://anonymous:anonymous@",
    "ftp://ftp.",
    "ftps://",
    "sftp://",
    "smb://",
    "nfs://",
    "ftp://",
    "dav://",
    "news:",
    "telnet://",
    "imap:",
    "rtsp://",
    "urn:",
    "pop:",
    "sip:",
    "sips:",
    "tftp:",
    "btspp://",
    "btl2cap://",
    "btgoep://",
    "tcpobex://",
    "irdaobex://",
    "file://",
    "urn:epc:id:",
    "urn:epc:tag:",
    "urn:epc:pat:",
    "urn:epc:raw:",
    "urn:epc:",
    "urn:nfc:",
];

impl Record {
    /// (TNF, type, id, payload) as stored on a tag.
    fn parts(&self) -> (u8, Vec<u8>, Vec<u8>, Vec<u8>) {
        match self {
            Record::Link(url) => {
                // The longest matching prefix, so https://www. wins over https://.
                let (code, prefix) = URI_PREFIXES
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|(_, prefix)| url.starts_with(**prefix))
                    .max_by_key(|(_, prefix)| prefix.len())
                    .unwrap_or((0, &""));
                let mut payload = vec![code as u8];
                payload.extend_from_slice(url[prefix.len()..].as_bytes());
                (1, b"U".to_vec(), Vec::new(), payload)
            }
            Record::Text { text, lang } => {
                let lang = lang.as_bytes();
                let mut payload = vec![lang.len() as u8];
                payload.extend_from_slice(lang);
                payload.extend_from_slice(text.as_bytes());
                (1, b"T".to_vec(), Vec::new(), payload)
            }
            Record::App(package) => (4, b"android.com:pkg".to_vec(), Vec::new(), package.as_bytes().to_vec()),
            Record::Mime { kind, data } => (2, kind.as_bytes().to_vec(), Vec::new(), data.clone()),
            Record::Other { tnf, kind, id, payload } => (*tnf, kind.clone(), id.clone(), payload.clone()),
        }
    }

    /// The record a tag stored. One it can't decode, such as a link that isn't UTF-8, stays as
    /// [`Record::Other`] so the rest of the message still reads.
    fn from_parts(tnf: u8, kind: Vec<u8>, id: Vec<u8>, payload: Vec<u8>) -> Record {
        Self::decode(tnf, &kind, &payload).unwrap_or(Record::Other { tnf, kind, id, payload })
    }

    fn decode(tnf: u8, kind: &[u8], payload: &[u8]) -> Result<Record, NfcError> {
        let utf8 = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).map_err(|_| NfcError::Invalid);
        Ok(match (tnf, kind) {
            (1, b"U") => {
                let (code, rest) = payload.split_first().ok_or(NfcError::Invalid)?;
                let prefix = URI_PREFIXES.get(*code as usize).copied().unwrap_or("");
                Record::Link(format!("{prefix}{}", utf8(rest)?))
            }
            (1, b"T") => {
                let (status, rest) = payload.split_first().ok_or(NfcError::Invalid)?;
                let lang_len = (status & 0x3F) as usize;
                if rest.len() < lang_len {
                    return Err(NfcError::Invalid);
                }
                let (lang, text) = rest.split_at(lang_len);
                let text = if status & 0x80 != 0 { utf16(text)? } else { utf8(text)? };
                Record::Text {
                    text,
                    lang: utf8(lang)?,
                }
            }
            (3, _) => Record::Link(utf8(kind)?),
            (4, b"android.com:pkg") => Record::App(utf8(payload)?),
            (2, _) => Record::Mime {
                kind: utf8(kind)?,
                data: payload.to_vec(),
            },
            _ => return Err(NfcError::Invalid),
        })
    }
}

/// UTF-16 text, big-endian unless a byte order mark says otherwise.
fn utf16(bytes: &[u8]) -> Result<String, NfcError> {
    if bytes.len() % 2 != 0 {
        return Err(NfcError::Invalid);
    }
    let (little, body) = match bytes {
        [0xFF, 0xFE, rest @ ..] => (true, rest),
        [0xFE, 0xFF, rest @ ..] => (false, rest),
        _ => (false, bytes),
    };
    let units = body.chunks_exact(2).map(|b| {
        if little {
            u16::from_le_bytes([b[0], b[1]])
        } else {
            u16::from_be_bytes([b[0], b[1]])
        }
    });
    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        .map_err(|_| NfcError::Invalid)
}

/// What the platform says about the tag itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagInfo {
    /// The chip, where the platform names it, such as "NTAG215" or "MIFARE Ultralight".
    pub kind: Option<SharedString>,
    /// The bytes of NDEF the tag holds, where known.
    pub capacity: Option<usize>,
    /// Whether it can be written.
    pub writable: bool,
}

/// A tag that was read or written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tag {
    /// The NDEF message on the tag: after a write, the one written. Empty for a blank tag.
    pub message: Message,
    pub info: TagInfo,
}

/// Reads and writes tags on one platform. Each call shows the platform's scanning sheet (iOS) or
/// starts listening (Android) and finishes with the first tag that comes near. Starting a read or
/// write while one is in progress cancels the first, which fails with [`NfcError::Cancelled`];
/// dropping the returned task leaves the session running until it ends or [`cancel`] is called.
pub trait Nfc: 'static {
    fn availability(&self, cx: &mut App) -> Availability;
    fn read(&self, cx: &mut App) -> Task<Result<Tag, NfcError>>;
    fn write(&self, message: Message, cx: &mut App) -> Task<Result<Tag, NfcError>>;
    /// Ends a read or write in progress, which then fails with [`NfcError::Cancelled`]. A write
    /// cancelled as it finishes may still have reached the tag.
    fn cancel(&self, cx: &mut App);
    /// Opens the system's NFC settings, where there are any (Android).
    fn open_settings(&self, _cx: &mut App) {}
}

struct Installed(Rc<dyn Nfc>);

impl Global for Installed {}

fn backend(cx: &App) -> Option<Rc<dyn Nfc>> {
    cx.try_global::<Installed>().map(|installed| installed.0.clone())
}

/// Installs the backend, once at startup.
pub fn init(backend: impl Nfc, cx: &mut App) {
    cx.set_global(Installed(Rc::new(backend)));
}

/// Whether tags can be read now. Check it before showing NFC actions, and again when the app comes
/// back to the front, since Android's NFC can be turned off meanwhile.
pub fn availability(cx: &mut App) -> Availability {
    match backend(cx) {
        Some(backend) => backend.availability(cx),
        None => Availability::Unsupported,
    }
}

/// Reads the next tag that comes near.
pub fn read(cx: &mut App) -> Task<Result<Tag, NfcError>> {
    match backend(cx) {
        Some(backend) => backend.read(cx),
        None => Task::ready(Err(NfcError::Unsupported)),
    }
}

/// Writes `message` to the next tag that comes near, replacing what it holds. Fails with
/// [`NfcError::TooLarge`] before writing when the message doesn't fit a formatted tag; a blank tag
/// that has to be formatted first only finds out while writing.
pub fn write(message: Message, cx: &mut App) -> Task<Result<Tag, NfcError>> {
    match backend(cx) {
        Some(backend) => backend.write(message, cx),
        None => Task::ready(Err(NfcError::Unsupported)),
    }
}

/// Ends a read or write in progress.
pub fn cancel(cx: &mut App) {
    if let Some(backend) = backend(cx) {
        backend.cancel(cx);
    }
}

/// Opens the system's NFC settings (Android), for [`Availability::Off`].
pub fn open_settings(cx: &mut App) {
    if let Some(backend) = backend(cx) {
        backend.open_settings(cx);
    }
}

/// A pretend phone and tag for previews and tests, where there's no NFC: every read or write finds
/// the same NTAG215 sticker a moment later. It starts holding a link that opens the app, with a
/// line of text; what you write replaces it, through the same encoder and decoder as the real
/// backends.
pub struct DemoNfc {
    /// The tag's NDEF bytes.
    tag: Rc<RefCell<Vec<u8>>>,
    /// Bumped by every new read, write or cancel, so an older one knows it was cancelled.
    session: Rc<Cell<u64>>,
    /// Wakes the waiting read or write when it's cancelled, so it ends at once.
    waker: Rc<RefCell<Option<Waker>>>,
}

impl DemoNfc {
    /// An NTAG215's NDEF space.
    pub const CAPACITY: usize = 504;

    pub fn new() -> Self {
        let message =
            Message::app_link("https://ui.hyuskui.com/nfc/42", Some("com.hyuskui.gallery")).with(Record::Text {
                text: "Table 12, by the window".into(),
                lang: "en".into(),
            });
        Self {
            tag: Rc::new(RefCell::new(message.to_ndef().unwrap_or_default())),
            session: Rc::default(),
            waker: Rc::default(),
        }
    }

    fn info() -> TagInfo {
        TagInfo {
            kind: Some("NTAG215".into()),
            capacity: Some(Self::CAPACITY),
            writable: true,
        }
    }

    fn after(
        &self,
        cx: &mut App,
        finish: impl FnOnce(&RefCell<Vec<u8>>) -> Result<Tag, NfcError> + 'static,
    ) -> Task<Result<Tag, NfcError>> {
        let id = self.session.get() + 1;
        self.session.set(id);
        // The one this replaces ends now, as cancelled.
        if let Some(waker) = self.waker.borrow_mut().take() {
            waker.wake();
        }
        let (tag, session, waker) = (self.tag.clone(), self.session.clone(), self.waker.clone());
        let mut timer = Box::pin(cx.background_executor().timer(Duration::from_millis(1200)));
        let mut finish = Some(finish);
        cx.foreground_executor().spawn(future::poll_fn(move |poll| {
            if session.get() != id {
                return Poll::Ready(Err(NfcError::Cancelled));
            }
            *waker.borrow_mut() = Some(poll.waker().clone());
            match (timer.as_mut().poll(poll), finish.take()) {
                (Poll::Ready(()), Some(finish)) => Poll::Ready(finish(&tag)),
                (Poll::Ready(()), None) => Poll::Ready(Err(NfcError::Cancelled)),
                (Poll::Pending, finish_later) => {
                    finish = finish_later;
                    Poll::Pending
                }
            }
        }))
    }
}

impl Default for DemoNfc {
    fn default() -> Self {
        Self::new()
    }
}

impl Nfc for DemoNfc {
    fn availability(&self, _: &mut App) -> Availability {
        Availability::Ready
    }

    fn read(&self, cx: &mut App) -> Task<Result<Tag, NfcError>> {
        self.after(cx, |tag| {
            let bytes = tag.borrow();
            let message = if bytes.is_empty() {
                Message::default()
            } else {
                Message::from_ndef(&bytes)?
            };
            Ok(Tag {
                message,
                info: Self::info(),
            })
        })
    }

    fn write(&self, message: Message, cx: &mut App) -> Task<Result<Tag, NfcError>> {
        self.after(cx, move |tag| {
            let bytes = message.to_ndef()?;
            if bytes.len() > Self::CAPACITY {
                return Err(NfcError::TooLarge {
                    needed: bytes.len(),
                    capacity: Self::CAPACITY,
                });
            }
            let info = Self::info();
            *tag.borrow_mut() = bytes;
            Ok(Tag { message, info })
        })
    }

    fn cancel(&self, _: &mut App) {
        self.session.set(self.session.get() + 1);
        if let Some(waker) = self.waker.borrow_mut().take() {
            waker.wake();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_uses_the_longest_prefix() {
        let bytes = Message::link("https://www.example.com/a").to_ndef().unwrap();
        // MB|ME|SR, well-known, type "U", code 0x02 ("https://www.").
        assert_eq!(&bytes[..5], &[0xD1, 0x01, 0x0E, b'U', 0x02]);
        assert_eq!(&bytes[5..], b"example.com/a");
    }

    #[test]
    fn round_trips_every_kind() {
        let message = Message::app_link("https://hyuskui.com/p/42", Some("dev.hyuskui.gallery"))
            .with(Record::Text {
                text: "Table 12, by the window".into(),
                lang: "en".into(),
            })
            .with(Record::Mime {
                kind: "text/plain".into(),
                data: b"hi".to_vec(),
            })
            .with(Record::Link("myapp://product/42".into()))
            .with(Record::Other {
                tnf: 4,
                kind: b"example.com:x".to_vec(),
                id: b"7".to_vec(),
                payload: vec![1, 2],
            });
        assert_eq!(Message::from_ndef(&message.to_ndef().unwrap()), Ok(message));
    }

    #[test]
    fn long_payloads_use_four_length_bytes() {
        let text = "x".repeat(300);
        let message = Message::text(text.clone());
        let bytes = message.to_ndef().unwrap();
        assert_eq!(bytes[0] & 0x10, 0);
        assert_eq!(message.size(), Ok(1 + 1 + 4 + 1 + 1 + 2 + 300));
        assert_eq!(Message::from_ndef(&bytes).unwrap().text_value(), Some(text.as_str()));
    }

    #[test]
    fn reads_utf16_text_and_absolute_uris() {
        // Status 0x82: UTF-16, language "en"; then "hi" big-endian.
        let bytes = [0xD1, 0x01, 0x07, b'T', 0x82, b'e', b'n', 0x00, b'h', 0x00, b'i'];
        assert_eq!(Message::from_ndef(&bytes).unwrap().text_value(), Some("hi"));
        let mut absolute = vec![0xD3, 0x13, 0x00];
        absolute.extend_from_slice(b"https://example.com");
        assert_eq!(
            Message::from_ndef(&absolute).unwrap().link_value(),
            Some("https://example.com")
        );
    }

    #[test]
    fn joins_chunked_records() {
        // A text record in two chunks: MB|CF|SR then ME|SR with TNF 6.
        let bytes = [0xB1, 0x01, 0x03, b'T', 0x02, b'e', b'n', 0x56, 0x00, 0x02, b'h', b'i'];
        assert_eq!(Message::from_ndef(&bytes).unwrap().text_value(), Some("hi"));
    }

    #[test]
    fn empty_message_is_one_empty_record() {
        let empty = Message::default();
        assert_eq!(empty.to_ndef(), Ok(vec![0xD0, 0x00, 0x00]));
        assert_eq!(Message::from_ndef(&empty.to_ndef().unwrap()), Ok(Message::default()));
    }

    #[test]
    fn rejects_malformed_bytes() {
        assert_eq!(Message::from_ndef(&[]), Err(NfcError::Invalid));
        assert_eq!(
            Message::from_ndef(&[0xD1, 0x01, 0x09, b'U', 0x04]),
            Err(NfcError::Invalid)
        );
        // Trailing bytes after the last record.
        let mut bytes = Message::link("https://a.b").to_ndef().unwrap();
        bytes.push(0);
        assert_eq!(Message::from_ndef(&bytes), Err(NfcError::Invalid));
        // A continuation with nothing to continue.
        assert_eq!(Message::from_ndef(&[0xD6, 0x00, 0x00]), Err(NfcError::Invalid));
        // A type longer than NDEF allows.
        let long = Message::default().with(Record::Mime {
            kind: "a".repeat(256),
            data: vec![],
        });
        assert_eq!(long.to_ndef(), Err(NfcError::Invalid));
        // Language codes are short ASCII.
        let lang = |lang: &str| {
            Message::default().with(Record::Text {
                text: "hi".into(),
                lang: lang.into(),
            })
        };
        assert_eq!(lang(&"a".repeat(64)).to_ndef(), Err(NfcError::Invalid));
        assert_eq!(lang("é").to_ndef(), Err(NfcError::Invalid));
        // Records that can't stand alone.
        let other = |tnf: u8, payload: Vec<u8>| {
            Message::default().with(Record::Other {
                tnf,
                kind: vec![],
                id: vec![],
                payload,
            })
        };
        assert_eq!(other(6, vec![]).to_ndef(), Err(NfcError::Invalid));
        assert_eq!(other(7, vec![]).to_ndef(), Err(NfcError::Invalid));
        assert_eq!(other(0, vec![1]).to_ndef(), Err(NfcError::Invalid));
        assert_eq!(other(2, vec![1]).to_ndef(), Err(NfcError::Invalid));
    }

    #[test]
    fn keeps_undecodable_records() {
        // A link record whose text isn't UTF-8, then a good text record.
        let bytes = [
            0x91, 0x01, 0x02, b'U', 0x04, 0xFF, 0x51, 0x01, 0x04, b'T', 0x02, b'e', b'n', b'!',
        ];
        let message = Message::from_ndef(&bytes).unwrap();
        assert!(matches!(message.records[0], Record::Other { tnf: 1, .. }));
        assert_eq!(message.text_value(), Some("!"));
    }
}
