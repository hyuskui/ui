use std::{collections::HashMap, rc::Rc};

use gpui::{
    canvas, div, fill, point, prelude::*, px, AnyElement, App, Bounds, Global, Hsla, Pixels,
    SharedString, Window,
};
use hyuskui_qrcode as qr;

pub use hyuskui_qrcode::Ecc;

/// Light modules around the symbol by default. The standard asks for 4; phone scanners read 2
/// reliably, and the smaller margin suits a card or dialog. Use `.quiet_zone(4)` for print, or
/// when the code sits on a busy background.
const DEFAULT_QUIET_ZONE: usize = 2;

/// Share of the symbol's side a logo may cover. With `Ecc::High` about 30% of the codewords can
/// be lost; a square this size hides under 5% of the modules, which leaves room for smudges and
/// glare as well.
const LOGO_SHARE: f32 = 0.22;

/// The dark modules of a symbol, row by row, and its side in modules.
struct Modules {
    size: usize,
    dark: Vec<bool>,
}

/// Recently encoded symbols, so a redraw doesn't run the encoder again. A `QrCode` has no id to
/// key element state by, and the same text gives the same symbol anyway.
#[derive(Default)]
struct QrCache(HashMap<(SharedString, Ecc), Option<Rc<Modules>>>);

impl Global for QrCache {}

/// Enough for every code on a screen; past it the cache starts over.
const QR_CACHE_LIMIT: usize = 64;

fn encode(data: &SharedString, ecc: Ecc, cx: &mut App) -> Option<Rc<Modules>> {
    let key = (data.clone(), ecc);
    if let Some(found) = cx.try_global::<QrCache>().and_then(|cache| cache.0.get(&key)) {
        return found.clone();
    }
    let modules = qr::QrCode::encode(data.as_bytes(), ecc).ok().map(|code| {
        let size = code.size();
        let dark = (0..size * size).map(|ix| code.module(ix % size, ix / size)).collect();
        Rc::new(Modules { size, dark })
    });
    let cache = cx.default_global::<QrCache>();
    if cache.0.len() >= QR_CACHE_LIMIT {
        cache.0.clear();
    }
    cache.0.insert(key, modules.clone());
    modules
}

/// A QR code drawn from its text, for things like a wallet's receive address.
///
/// The encoder is hyuskui's own `hyuskui-qrcode` crate, which has no dependencies, so the modules
/// on screen come only from code in this repository.
///
/// It is black on white in every theme: many scanners can't read light-on-dark codes, and the
/// quiet zone needs to be lighter than the modules even on a dark page. Override with
/// `.foreground()` and `.background()` if your colors keep that contrast.
///
/// For the smallest symbol, uppercase what you can. A bare BIP-21 URI such as
/// `BITCOIN:BC1Q...` is then all alphanumeric-mode characters, which need fewer modules than bytes.
/// That stops working once you add `?amount=` or other parameters: `?` and `=` are outside the
/// alphanumeric set, so the whole string falls back to byte mode (and parameter names should stay
/// lowercase anyway). An EIP-681 `ethereum:0x...` URI is mixed-case hex and always uses bytes.
///
/// Text too long for a version 40 symbol renders as an empty box.
#[derive(IntoElement)]
pub struct QrCode {
    data: SharedString,
    size: Pixels,
    ecc: Ecc,
    quiet_zone: usize,
    foreground: Hsla,
    background: Hsla,
    logo: Option<AnyElement>,
}

impl QrCode {
    pub fn new(data: impl Into<SharedString>) -> Self {
        Self {
            data: data.into(),
            size: px(192.0),
            ecc: Ecc::Medium,
            quiet_zone: DEFAULT_QUIET_ZONE,
            foreground: gpui::black(),
            background: gpui::white(),
            logo: None,
        }
    }

    /// Width and height of the whole code, quiet zone included. Modules are snapped to whole
    /// device pixels so rows don't show seams; the leftover goes to the margin.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Error correction level. `Medium` by default; a logo raises it to `High`.
    pub fn ecc(mut self, ecc: Ecc) -> Self {
        self.ecc = ecc;
        self
    }

    /// Light margin around the symbol, in modules.
    pub fn quiet_zone(mut self, modules: usize) -> Self {
        self.quiet_zone = modules;
        self
    }

    pub fn foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.foreground = color.into();
        self
    }

    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.background = color.into();
        self
    }

    /// An element in the middle, such as a chain's mark. The code switches to `Ecc::High` and
    /// clears a square of modules about a fifth of its width for it, so it still scans.
    pub fn logo(mut self, logo: impl IntoElement) -> Self {
        self.logo = Some(logo.into_any_element());
        self
    }
}

impl RenderOnce for QrCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ecc = if self.logo.is_some() { Ecc::High } else { self.ecc };
        let code = encode(&self.data, ecc, cx);
        let side = f32::from(self.size);
        let scale = window.scale_factor();
        let snap = move |v: f32| (v * scale).round() / scale;

        let container = div()
            .relative()
            .flex_none()
            .size(self.size)
            .rounded_md()
            .overflow_hidden()
            .bg(self.background);
        let Some(code) = code else {
            return container;
        };

        let n = code.size;
        let total = n + 2 * self.quiet_zone;
        let module = ((side * scale / total as f32).floor().max(1.0)) / scale;
        // Top-left of the first module, relative to the box.
        let start = snap((side - module * n as f32) / 2.0);

        // A square of whole modules in the center, with matching margins on both sides.
        let hole = self.logo.as_ref().map(|_| {
            let mut len = (n as f32 * LOGO_SHARE).round() as usize;
            if (n - len) % 2 == 1 {
                len -= 1;
            }
            let from = (n - len) / 2;
            from..from + len
        });
        let in_hole = |x: usize, y: usize| hole.as_ref().is_some_and(|h| h.contains(&x) && h.contains(&y));

        // One quad per horizontal run of dark modules: (x, y, width) in px from the box origin.
        let mut runs: Vec<(f32, f32, f32)> = Vec::new();
        for y in 0..n {
            let mut x = 0;
            while x < n {
                if !code.dark[y * n + x] || in_hole(x, y) {
                    x += 1;
                    continue;
                }
                let run_start = x;
                while x < n && code.dark[y * n + x] && !in_hole(x, y) {
                    x += 1;
                }
                runs.push((
                    start + module * run_start as f32,
                    start + module * y as f32,
                    module * (x - run_start) as f32,
                ));
            }
        }

        let foreground = self.foreground;
        let symbol = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let ox = snap(f32::from(bounds.origin.x));
                let oy = snap(f32::from(bounds.origin.y));
                for &(x, y, width) in &runs {
                    let origin = point(px(ox + x), px(oy + y));
                    window.paint_quad(fill(Bounds::new(origin, gpui::size(px(width), px(module))), foreground));
                }
            },
        )
        .absolute()
        .size_full();

        let logo = hole.zip(self.logo).map(|(hole, logo)| {
            let offset = start + module * hole.start as f32;
            let len = module * hole.len() as f32;
            div()
                .absolute()
                .left(px(offset))
                .top(px(offset))
                .size(px(len))
                .p(px(module))
                .rounded_md()
                .bg(self.background)
                .flex()
                .items_center()
                .justify_center()
                .child(logo)
        });

        container.child(symbol).children(logo)
    }
}
