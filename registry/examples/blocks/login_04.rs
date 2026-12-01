//! login-04
//!
//! A login page with form and image.
//! @order 4

use std::sync::{Arc, LazyLock};

use gpui::{
    div, img, prelude::*, px, relative, svg, App, Context, Div, Entity, FontWeight, Image, ImageFormat,
    ObjectFit, Pixels, SharedString, TextRun, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonStyle, ButtonVariant};
use crate::ui::card::{Card, CardStyle};
use crate::ui::input::{InputStyle, TextInput};
use crate::icons::{APPLE, GOOGLE, META};

/// Tailwind's `md` and `lg` breakpoints, against the window width.
const MD: f32 = 768.0;
const LG: f32 = 1024.0;

/// A login page with form and image. Inputs live in keyed state; wire submit to your auth.
#[derive(Default)]
pub struct Login04;

impl Render for Login04 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let email = input("email", "m@example.com", false, window, cx);
        let password = input("password", "", true, window, cx);
        let md = window.viewport_size().width >= px(MD);
        let theme = cx.theme().clone();
        let form = field_group()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .text_center()
                    .child(div().text_2xl().line_height(px(32.0)).font_weight(FontWeight::BOLD).child("Welcome back"))
                    .child(
                        div()
                            .text_base()
                            .line_height(px(24.0))
                            .text_color(theme.muted_foreground)
                            .child("Login to your Acme Inc account"),
                    ),
            )
            .child(field().child(field_label("Email")).child(email))
            .child(password_field(password))
            .child(field().child(Button::new("submit", "Login").style(ButtonStyle::NewYork)))
            .child(separator("Or continue with", true, cx))
            .child(
                div()
                    .flex()
                    .gap_4()
                    .child(div().flex_1().flex().flex_col().child(social("apple", "", APPLE, cx)))
                    .child(div().flex_1().flex().flex_col().child(social("google", "", GOOGLE, cx)))
                    .child(div().flex_1().flex().flex_col().child(social("meta", "", META, cx))),
            )
            .child(description("Don't have an account? Sign up", &["Sign up"], window, cx));
        // One card, split from `md` up: the form, and the image clipped to the card's corners.
        let inner_radius = theme.radius_xl() - px(1.0);
        let content = div()
            .flex()
            // Half the card each from `md` up, like `md:grid-cols-2`.
            .child(div().when(md, |this| this.w(relative(0.5))).when(!md, |this| this.w_full()).p(if md { px(32.0) } else { px(24.0) }).child(form))
            .when(md, |this| {
                this.child(
                    div()
                        .w(relative(0.5))
                        .rounded_tr(inner_radius)
                        .rounded_br(inner_radius)
                        .overflow_hidden()
                        .child(image_panel(cx)),
                )
            });
        let card = Card::new().style(CardStyle::NewYork)
            .spacing(px(0.0))
            .child(content);
        let terms = description(
            "By clicking continue, you agree to our Terms of Service and Privacy Policy.",
            &["Terms of Service", "Privacy Policy"],
            window,
            cx,
        )
        .px_6();
        div()
            // Fills the preview edge to edge, like the block's `min-h-svh` page.
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p(if md { px(40.0) } else { px(24.0) })
            .bg(theme.muted)
            .text_color(theme.foreground)
            .child(
                div()
                    .w_full()
                    .max_w(if md { px(896.0) } else { px(384.0) })
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(card)
                    .child(terms),
            )
    }
}

/// shadcn's `FieldGroup`: fields 28px apart.
fn field_group() -> Div {
    div().w_full().flex().flex_col().gap_7()
}

/// A `Field`: 12px between its parts, as new-york lays them out.
fn field() -> Div {
    div().w_full().flex().flex_col().gap_3()
}

/// A new-york input in keyed state, so it keeps its text across renders.
fn input(
    id: &'static str,
    placeholder: &'static str,
    password: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextInput> {
    window.use_keyed_state(id, cx, move |_, cx| {
        let input = TextInput::new(cx).style(InputStyle::NewYork).placeholder(placeholder);
        if password { input.password() } else { input }
    })
}

/// `FieldLabel`: 14px medium text on a `leading-snug` line.
fn field_label(text: &'static str) -> Div {
    div().text_sm().line_height(px(19.25)).font_weight(FontWeight::MEDIUM).child(text)
}

/// The password field: its label row also holds the reset link.
fn password_field(input: Entity<TextInput>) -> Div {
    field()
        .child(
            div()
                .h(px(20.0))
                .flex()
                .items_center()
                .child(field_label("Password"))
                .child(
                    div()
                        .id("forgot")
                        .ml_auto()
                        .text_sm()
                        .line_height(px(20.0))
                        .cursor_pointer()
                        .hover(|style| style.underline())
                        .child("Forgot your password?"),
                ),
        )
        .child(input)
}

/// `FieldDescription`: muted 14px text on 21px lines, centered here, with its links
/// underlined. Words wrap one by one like a browser's text, each at its exact shaped width (a
/// text element rounds its width up to a whole pixel, which would wrap lines early).
fn description(text: &'static str, links: &[&'static str], window: &Window, cx: &App) -> Div {
    let font = window.text_style().font();
    let width = |word: &str| -> Pixels {
        let run = TextRun {
            len: word.len(),
            font: font.clone(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window.text_system().shape_line(SharedString::from(word.to_string()), px(14.0), &[run], None).width
    };
    let linked = |at: usize| links.iter().any(|link| text.find(link).is_some_and(|start| (start..start + link.len()).contains(&at)));
    let mut words = Vec::new();
    let mut start = 0;
    for word in text.split_inclusive(' ') {
        let bare = word.trim_end();
        // The space after a link's last word isn't part of the link.
        let underlined = linked(start);
        let space_underlined = underlined && linked(start + bare.len());
        let space = &word[bare.len()..];
        let unit = div()
            .flex()
            .flex_none()
            .w(width(word))
            .child(div().when(underlined, |this| this.underline()).child(bare.to_string()))
            .when(!space.is_empty(), |this| {
                this.child(div().flex_1().when(space_underlined, |this| this.underline()).child(space.to_string()))
            });
        words.push(unit);
        start += word.len();
    }
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .justify_center()
        .text_sm()
        .line_height(px(21.0))
        .text_color(cx.theme().muted_foreground)
        .children(words)
}

/// `FieldSeparator`: a rule with a word on it. Its -8px margins pull the fields around it in.
/// The word sits on the card's color inside a card, else on the page's.
fn separator(text: &'static str, on_card: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let bg = if on_card { theme.card } else { theme.background };
    div()
        .relative()
        .my(px(-8.0))
        .h(px(20.0))
        .flex()
        .justify_center()
        .text_sm()
        .line_height(px(20.0))
        .child(div().absolute().left_0().right_0().top(px(10.0)).h(px(1.0)).bg(theme.border))
        .child(div().relative().px_2().bg(bg).text_color(theme.muted_foreground).child(text))
}

/// A new-york outline button with a brand mark. An empty `label` leaves only the mark, as
/// when shadcn hides the text with `sr-only`.
fn social(id: &'static str, label: &'static str, mark: &'static [u8], cx: &App) -> Button {
    Button::new(id, label)
        .style(ButtonStyle::NewYork)
        .variant(ButtonVariant::Outline)
        .leading(svg().data(mark).size(px(16.0)).text_color(cx.theme().foreground))
}

/// shadcn's `/placeholder.svg`: a gray square with a faint image glyph at its center.
const PLACEHOLDER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="1200" fill="none"><rect width="1200" height="1200" fill="#EAEAEA" rx="3"/><g opacity=".5"><g opacity=".5"><path fill="#FAFAFA" d="M600.709 736.5c-75.454 0-136.621-61.167-136.621-136.62 0-75.454 61.167-136.621 136.621-136.621 75.453 0 136.62 61.167 136.62 136.621 0 75.453-61.167 136.62-136.62 136.62Z"/><path stroke="#C9C9C9" stroke-width="2.418" d="M600.709 736.5c-75.454 0-136.621-61.167-136.621-136.62 0-75.454 61.167-136.621 136.621-136.621 75.453 0 136.62 61.167 136.62 136.621 0 75.453-61.167 136.62-136.62 136.62Z"/></g><path stroke="url(#a)" stroke-width="2.418" d="M0-1.209h553.581" transform="scale(1 -1) rotate(45 1163.11 91.165)"/><path stroke="url(#b)" stroke-width="2.418" d="M404.846 598.671h391.726"/><path stroke="url(#c)" stroke-width="2.418" d="M599.5 795.742V404.017"/><path stroke="url(#d)" stroke-width="2.418" d="m795.717 796.597-391.441-391.44"/><path fill="#fff" d="M600.709 656.704c-31.384 0-56.825-25.441-56.825-56.824 0-31.384 25.441-56.825 56.825-56.825 31.383 0 56.824 25.441 56.824 56.825 0 31.383-25.441 56.824-56.824 56.824Z"/><g clip-path="url(#e)"><path fill="#666" fill-rule="evenodd" d="M616.426 586.58h-31.434v16.176l3.553-3.554.531-.531h9.068l.074-.074 8.463-8.463h2.565l7.18 7.181V586.58Zm-15.715 14.654 3.698 3.699 1.283 1.282-2.565 2.565-1.282-1.283-5.2-5.199h-6.066l-5.514 5.514-.073.073v2.876a2.418 2.418 0 0 0 2.418 2.418h26.598a2.418 2.418 0 0 0 2.418-2.418v-8.317l-8.463-8.463-7.181 7.181-.071.072Zm-19.347 5.442v4.085a6.045 6.045 0 0 0 6.046 6.045h26.598a6.044 6.044 0 0 0 6.045-6.045v-7.108l1.356-1.355-1.282-1.283-.074-.073v-17.989h-38.689v23.43l-.146.146.146.147Z" clip-rule="evenodd"/></g><path stroke="#C9C9C9" stroke-width="2.418" d="M600.709 656.704c-31.384 0-56.825-25.441-56.825-56.824 0-31.384 25.441-56.825 56.825-56.825 31.383 0 56.824 25.441 56.824 56.825 0 31.383-25.441 56.824-56.824 56.824Z"/></g><defs><linearGradient id="a" x1="554.061" x2="-.48" y1=".083" y2=".087" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="b" x1="796.912" x2="404.507" y1="599.963" y2="599.965" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="c" x1="600.792" x2="600.794" y1="403.677" y2="796.082" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="d" x1="404.85" x2="796.972" y1="403.903" y2="796.02" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><clipPath id="e"><path fill="#fff" d="M581.364 580.535h38.689v38.689h-38.689z"/></clipPath></defs></svg>"##;

/// The placeholder image, decoded once. Swap in your own.
static PLACEHOLDER: LazyLock<Arc<Image>> =
    LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Svg, PLACEHOLDER_SVG.as_bytes().to_vec())));

/// The image panel: `bg-muted` under the image, which covers it. In dark mode shadcn dims the
/// image to a fifth of its brightness (`dark:brightness-[0.2]`), drawn here as a black veil.
fn image_panel(cx: &App) -> Div {
    let theme = cx.theme();
    let dark = theme.background.l < 0.5;
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(theme.muted)
        .child(img(PLACEHOLDER.clone()).absolute().inset_0().size_full().object_fit(ObjectFit::Cover))
        .when(dark, |this| this.child(div().absolute().inset_0().bg(gpui::black().opacity(0.8))))
}
