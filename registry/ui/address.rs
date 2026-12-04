use std::time::Duration;

use gpui::{
    canvas, div, fill, hsla, point, prelude::*, px, size, svg, App, Bounds, ClipboardItem, Context, Corners, ElementId,
    FontWeight, Hsla, Pixels, SharedString, Task, Window,
};

use crate::ui::chains::{detect_address, truncate, AddressKind};
use crate::icons::{CHECK, COPY};
use crate::theme::ActiveTheme;
use crate::ui::tooltip::Tooltip;

const MONO: &str = "Geist Mono";
const COPIED_FOR: Duration = Duration::from_millis(1200);

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AddressSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// How much of the address to show. Short is enough to recognize an address you know; Medium
/// makes a lookalike (same first and last four) harder to pass off; Full is for confirm screens.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum AddressTruncation {
    /// `0xd8dA…6045`
    #[default]
    Short,
    /// `0xd8dA6B…6045`
    Medium,
    Full,
}

/// The copy button's check is a moment of feedback the app has no reason to own, and it needs a
/// timer to reset, so it lives here.
#[derive(Default)]
struct CopyState {
    copied: bool,
    reset: Option<Task<()>>,
}

impl CopyState {
    fn copied(&mut self, cx: &mut Context<Self>) {
        self.copied = true;
        cx.notify();
        // Replacing the task drops, and so cancels, the reset from an earlier click.
        self.reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            this.update(cx, |state, cx| {
                state.copied = false;
                cx.notify();
            })
            .ok();
        }));
    }
}

/// An account: an identicon, an optional name (ENS, SNS), the address shortened in monospace,
/// and a copy button. Hovering the address shows it in full.
///
/// ```ignore
/// Address::new("vitalik", "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045").name("vitalik.eth")
/// ```
#[derive(IntoElement)]
pub struct Address {
    id: ElementId,
    address: SharedString,
    name: Option<SharedString>,
    size: AddressSize,
    truncation: AddressTruncation,
    identicon: bool,
    copyable: bool,
    tooltip: bool,
}

impl Address {
    /// `id` keys the copy button's state, so give each address on screen its own.
    pub fn new(id: impl Into<ElementId>, address: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            address: address.into(),
            name: None,
            size: AddressSize::default(),
            truncation: AddressTruncation::default(),
            identicon: true,
            copyable: true,
            tooltip: true,
        }
    }

    /// A resolved name such as `vitalik.eth`, shown before the address. Resolve it yourself and
    /// check it maps back to this address; the component only displays it.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn size(mut self, size: AddressSize) -> Self {
        self.size = size;
        self
    }

    pub fn truncation(mut self, truncation: AddressTruncation) -> Self {
        self.truncation = truncation;
        self
    }

    pub fn identicon(mut self, identicon: bool) -> Self {
        self.identicon = identicon;
        self
    }

    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }

    /// The full address in a tooltip on hover. On by default; off for `Full` makes no difference.
    pub fn tooltip(mut self, tooltip: bool) -> Self {
        self.tooltip = tooltip;
        self
    }
}

impl RenderOnce for Address {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| CopyState::default());
        let copied = state.read(cx).copied;
        let theme = cx.theme();
        let (foreground, muted_fg, accent, radius) =
            (theme.foreground, theme.muted_foreground, theme.accent, theme.radius);

        let (avatar, button, icon) = match self.size {
            AddressSize::Sm => (px(16.0), px(20.0), px(12.0)),
            AddressSize::Md => (px(20.0), px(24.0), px(14.0)),
            AddressSize::Lg => (px(24.0), px(28.0), px(16.0)),
        };
        let text = |el: gpui::Div| match self.size {
            AddressSize::Sm => el.text_xs(),
            AddressSize::Md => el.text_sm(),
            AddressSize::Lg => el.text_base(),
        };

        let shown: SharedString = match self.truncation {
            AddressTruncation::Short => truncate(&self.address, 4, 4).into(),
            AddressTruncation::Medium => truncate(&self.address, 6, 4).into(),
            AddressTruncation::Full => self.address.clone(),
        };
        let shortened = shown != self.address;
        // With a name the address is secondary, so it steps back to the muted color.
        let address = text(div())
            .font_family(MONO)
            .text_color(if self.name.is_some() { muted_fg } else { foreground })
            .child(shown);
        let address = if self.tooltip && shortened {
            Tooltip::new((self.id.clone(), "full-address"), self.address.clone())
                .trigger(address)
                .into_any_element()
        } else {
            address.into_any_element()
        };

        let copy = self.copyable.then(|| {
            let full = self.address.clone();
            div()
                .id("copy")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(button)
                .rounded(radius)
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(full.to_string()));
                    state.update(cx, |state, cx| state.copied(cx));
                })
                .child(
                    svg()
                        .data(if copied { CHECK } else { COPY })
                        .flex_none()
                        .size(icon)
                        .text_color(muted_fg),
                )
        });

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .min_w_0()
            .when(self.identicon, |this| this.child(identicon(&self.address, avatar)))
            .when_some(self.name, |this, name| {
                this.child(
                    text(div())
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(foreground)
                        .child(name),
                )
            })
            .child(address)
            .children(copy)
    }
}

/// A blockies-style identicon: an 8x8 grid mirrored left to right in three colors, all derived
/// from the address. The same address always draws the same picture, which helps people notice
/// when a pasted address is not the one they meant. EVM and bech32 addresses are read
/// case-insensitively, so a checksummed and a lowercase copy match; base58 (Solana, legacy
/// Bitcoin) is case-sensitive, so it is read as written.
pub fn identicon(address: &str, side: Pixels) -> impl IntoElement {
    let case_insensitive = matches!(
        detect_address(address),
        Some(AddressKind::Evm | AddressKind::BitcoinSegwit | AddressKind::BitcoinTaproot)
    );
    let seed = if case_insensitive {
        address.to_lowercase()
    } else {
        address.to_string()
    };
    let mut rng = Blockies::new(&seed);
    let (fg, bg, spot) = (rng.color(), rng.color(), rng.color());
    let mut cells = [0u8; 64];
    for y in 0..8 {
        for x in 0..4 {
            // 0 shows the background, 1 the main color, 2 or more the spot color.
            let value = (rng.next() * 2.3).floor() as u8;
            cells[y * 8 + x] = value;
            cells[y * 8 + 7 - x] = value;
        }
    }

    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let cell = bounds.size.width / 8.0;
            // GPUI clips neither canvas nor overflow_hidden to rounded corners, so the rounding is
            // painted: on the background, and on whichever corner cells are drawn over it.
            let r = cell;
            window.paint_quad(fill(bounds, bg).corner_radii(r));
            for (ix, &value) in cells.iter().enumerate() {
                if value == 0 {
                    continue;
                }
                let (x, y) = (ix % 8, ix / 8);
                let corner = |at_x: usize, at_y: usize| if x == at_x && y == at_y { r } else { px(0.0) };
                let origin = bounds.origin + point(cell * x as f32, cell * y as f32);
                window.paint_quad(
                    fill(
                        Bounds::new(origin, size(cell, cell)),
                        if value == 1 { fg } else { spot },
                    )
                    .corner_radii(Corners {
                        top_left: corner(0, 0),
                        top_right: corner(7, 0),
                        bottom_right: corner(7, 7),
                        bottom_left: corner(0, 7),
                    }),
                );
            }
        },
    )
    .flex_none()
    .size(side)
}

/// The xorshift generator from the ethereum-blockies library, seeded from the address text. It
/// runs on wrapping 32-bit integers, as JavaScript's bitwise operators do.
struct Blockies {
    seed: [i32; 4],
}

impl Blockies {
    fn new(text: &str) -> Self {
        let mut seed = [0i32; 4];
        for (i, unit) in text.encode_utf16().enumerate() {
            let s = seed[i % 4];
            seed[i % 4] = (s << 5).wrapping_sub(s).wrapping_add(unit as i32);
        }
        Self { seed }
    }

    /// A number in [0, 2): the original divides by 2^31, not 2^32, and the picture depends on it.
    fn next(&mut self) -> f64 {
        let t = self.seed[0] ^ (self.seed[0] << 11);
        self.seed[0] = self.seed[1];
        self.seed[1] = self.seed[2];
        self.seed[2] = self.seed[3];
        self.seed[3] = self.seed[3] ^ (self.seed[3] >> 19) ^ t ^ (t >> 8);
        self.seed[3] as u32 as f64 / 2_147_483_648.0
    }

    /// Hue anywhere, saturation 40% up, lightness centered on 50%; CSS clamps the overshoot.
    fn color(&mut self) -> Hsla {
        let h = (self.next() * 360.0).floor() % 360.0;
        let s = (self.next() * 60.0 + 40.0).min(100.0);
        let l = ((self.next() + self.next() + self.next() + self.next()) * 25.0).min(100.0);
        hsla(h as f32 / 360.0, s as f32 / 100.0, l as f32 / 100.0, 1.0)
    }
}
