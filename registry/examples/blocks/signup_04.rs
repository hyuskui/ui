//! signup-04
//!
//! A signup page with form and image.
//! @order 4

use std::sync::{Arc, LazyLock};

use gpui::{div, img, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, Hsla, Image, ImageFormat, ObjectFit, SharedString, TextRun, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonStyle, ButtonVariant};
use crate::ui::card::{Card, CardStyle};
use crate::ui::field::{Field, FieldStyle};
use crate::ui::input::{InputStyle, TextInput};
use crate::icons::{APPLE, GOOGLE, META};

/// A signup page with form and image. Inputs live in keyed state; wire submit to your auth.
#[derive(Default)]
pub struct Signup04;

impl Render for Signup04 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let input = |id: &'static str, placeholder: &'static str, password: bool, window: &mut Window, cx: &mut Context<Self>| -> Entity<TextInput> {
            window.use_keyed_state(id, cx, move |_, cx| {
                let input = TextInput::new(cx).style(InputStyle::NewYork).placeholder(placeholder);
                if password { input.password() } else { input }
            })
        };
        let email = input("email", "m@example.com", false, window, cx);
        let password = input("password", "", true, window, cx);
        let confirm = input("confirm-password", "", true, window, cx);
        let theme = cx.theme().clone();
        let field = || Field::new().style(FieldStyle::NewYork);
        let md = window.viewport_size().width >= px(768.0);
        // An icon-only outline button that shares its row equally, like `grid-cols-3`.
        let social = |id: &'static str, icon: &'static [u8]| {
            div().flex_1().min_w_0().child(
                Button::new(id, "")
                    .style(ButtonStyle::NewYork)
                    .variant(ButtonVariant::Outline)
                    .leading(svg().data(icon).size(px(16.0)).text_color(theme.foreground)),
            )
        };

        // `FieldGroup`: 28px between fields.
        let form = div()
            .flex()
            .flex_col()
            .gap(px(28.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .text_center()
                    .child(div().text_2xl().line_height(px(32.0)).font_weight(FontWeight::BOLD).child("Create your account"))
                    .child(
                        div()
                            .text_sm()
                            .line_height(px(20.0))
                            .text_color(theme.muted_foreground)
                            .child("Enter your email below to create your account"),
                    ),
            )
            .child(
                field()
                    .label("Email")
                    .description("We'll use this to contact you. We will not share your email with anyone else.")
                    .child(email),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .child(div().flex_1().min_w_0().child(field().label("Password").child(password)))
                            .child(div().flex_1().min_w_0().child(field().label("Confirm Password").child(confirm))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .line_height(px(21.0))
                            .text_color(theme.muted_foreground)
                            .child("Must be at least 8 characters long."),
                    ),
            )
            .child(Button::new("submit", "Create Account").style(ButtonStyle::NewYork))
            .child(separator("Or continue with", theme.card, cx))
            .child(div().flex().gap_4().child(social("apple", APPLE)).child(social("google", GOOGLE)).child(social("meta", META)))
            .child(description(&[("Already have an account? ", false), ("Sign in", true)], window, cx));

        // `Card className="overflow-hidden p-0"`: the form and, from 768px up, the image side by
        // side, the image clipped to the card's corners.
        let inner = theme.radius_xl() - px(1.0);
        let content = div()
            .flex()
            .child(div().when(md, |this| this.w_1_2()).when(!md, |this| this.w_full()).p(px(if md { 32.0 } else { 24.0 })).child(form))
            .when(md, |this| {
                this.child(div().w_1_2().rounded_r(inner).overflow_hidden().child(placeholder(cx)))
            });
        let page = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p(px(if md { 40.0 } else { 24.0 }))
            .bg(theme.muted)
            .text_color(theme.foreground)
            .child(
                div()
                    .w_full()
                    .max_w(px(if md { 896.0 } else { 384.0 }))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(Card::new().style(CardStyle::NewYork).spacing(px(0.0)).child(content))
                    .child(div().px_6().child(description(
                        &[
                            ("By clicking continue, you agree to our ", false),
                            ("Terms of Service", true),
                            (" and ", false),
                            ("Privacy Policy", true),
                            (".", false),
                        ],
                        window,
                        cx,
                    ))),
            );
        full_page(page, window, cx)
    }
}

/// shadcn's blocks are whole pages: this draws `page` over the preview's full frame, past its
/// 24px inset, and grows the frame when the page is taller than it.
fn full_page(page: Div, window: &mut Window, cx: &mut App) -> Div {
    const INSET: f32 = 24.0;
    // The page's own height at the last width it was measured at. A page held to the frame's
    // height can't show how tall its content is, so after a width change one frame lays it out
    // without that floor to measure it.
    let state = window.use_keyed_state("page-height", cx, |_, _| (px(0.0), px(-1.0)));
    let (height, measured_at) = *state.read(cx);
    let viewport = window.viewport_size();
    let width = viewport.width;
    let probing = measured_at != width;
    if probing {
        window.request_animation_frame();
    }
    // Sized from the window rather than `size_full`, which resolves against the stage's outer
    // box and would overflow its padding.
    let inset = px(2.0 * INSET);
    div()
        .relative()
        .flex_none()
        .w(width - inset)
        .h(viewport.height - inset)
        .when(!probing, |this| this.min_h(height - inset))
        .child(
            div()
                .absolute()
                .top(px(-INSET))
                .left(px(-INSET))
                .right(px(-INSET))
                .bottom(px(-INSET))
                .when(probing, |this| {
                    this.on_children_prepainted(move |bounds, _, cx| {
                        if let Some(page) = bounds.first() {
                            let needed = page.size.height;
                            state.update(cx, |state, _| *state = (needed, width));
                        }
                    })
                })
                .child(if probing { page } else { page.min_h_full() }),
        )
}

/// A centered, muted `FieldDescription` (14px on 21px lines) whose `true` parts are underlined
/// links. It wraps between words like the browser: each word is a unit, given its exact shaped
/// width since GPUI rounds a text element's width up to a whole pixel.
fn description(parts: &[(&'static str, bool)], window: &Window, cx: &App) -> Div {
    let theme = cx.theme();
    let (muted_fg, primary) = (theme.muted_foreground, theme.primary);
    let font = window.text_style().font();
    let measure = |text: &str| {
        let run = TextRun { len: text.len(), font: font.clone(), color: muted_fg, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_string()), px(14.0), &[run], None).width
    };
    // Words keep their trailing space; one that follows no space (like the period after a link)
    // joins the word before it.
    let mut units: Vec<Vec<(String, bool)>> = Vec::new();
    for &(text, link) in parts {
        for word in text.split_inclusive(' ') {
            let joins = units.last().and_then(|unit| unit.last()).is_some_and(|(prev, _)| !prev.ends_with(' '));
            match units.last_mut() {
                Some(unit) if joins || word.trim().is_empty() => unit.push((word.to_string(), link)),
                _ => units.push(vec![(word.to_string(), link)]),
            }
        }
    }
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .justify_center()
        .text_sm()
        .line_height(px(21.0))
        .text_color(muted_fg)
        .children(units.into_iter().enumerate().map(|(ix, unit)| {
            let width = unit.iter().map(|(text, _)| measure(text)).fold(px(0.0), |sum, w| sum + w);
            div().id(("word", ix)).flex().flex_none().w(width).children(unit.into_iter().map(move |(text, link)| {
                div()
                    .whitespace_nowrap()
                    .when(link, |this| this.underline().cursor_pointer().hover(move |style| style.text_color(primary)))
                    .child(text)
            }))
        }))
}

/// shadcn's `FieldSeparator`: a hairline with the text centered on it, on a patch of `fill` so
/// the line stops short of the words. It hangs 8px into the gaps around it (`-my-2`).
fn separator(text: &'static str, fill: Hsla, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .relative()
        .h(px(20.0))
        .my(px(-8.0))
        .flex()
        .justify_center()
        .text_sm()
        .line_height(px(20.0))
        .child(div().absolute().left_0().right_0().top(px(10.0)).h(px(1.0)).bg(theme.border))
        .child(div().relative().px_2().bg(fill).text_color(theme.muted_foreground).child(text))
}

/// shadcn's `/placeholder.svg`, the stand-in its blocks show where a photo goes.
const PLACEHOLDER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="1200" fill="none"><rect width="1200" height="1200" fill="#EAEAEA" rx="3"/><g opacity=".5"><g opacity=".5"><path fill="#FAFAFA" d="M600.709 736.5c-75.454 0-136.621-61.167-136.621-136.62 0-75.454 61.167-136.621 136.621-136.621 75.453 0 136.62 61.167 136.62 136.621 0 75.453-61.167 136.62-136.62 136.62Z"/><path stroke="#C9C9C9" stroke-width="2.418" d="M600.709 736.5c-75.454 0-136.621-61.167-136.621-136.62 0-75.454 61.167-136.621 136.621-136.621 75.453 0 136.62 61.167 136.62 136.621 0 75.453-61.167 136.62-136.62 136.62Z"/></g><path stroke="url(#a)" stroke-width="2.418" d="M0-1.209h553.581" transform="scale(1 -1) rotate(45 1163.11 91.165)"/><path stroke="url(#b)" stroke-width="2.418" d="M404.846 598.671h391.726"/><path stroke="url(#c)" stroke-width="2.418" d="M599.5 795.742V404.017"/><path stroke="url(#d)" stroke-width="2.418" d="m795.717 796.597-391.441-391.44"/><path fill="#fff" d="M600.709 656.704c-31.384 0-56.825-25.441-56.825-56.824 0-31.384 25.441-56.825 56.825-56.825 31.383 0 56.824 25.441 56.824 56.825 0 31.383-25.441 56.824-56.824 56.824Z"/><g clip-path="url(#e)"><path fill="#666" fill-rule="evenodd" d="M616.426 586.58h-31.434v16.176l3.553-3.554.531-.531h9.068l.074-.074 8.463-8.463h2.565l7.18 7.181V586.58Zm-15.715 14.654 3.698 3.699 1.283 1.282-2.565 2.565-1.282-1.283-5.2-5.199h-6.066l-5.514 5.514-.073.073v2.876a2.418 2.418 0 0 0 2.418 2.418h26.598a2.418 2.418 0 0 0 2.418-2.418v-8.317l-8.463-8.463-7.181 7.181-.071.072Zm-19.347 5.442v4.085a6.045 6.045 0 0 0 6.046 6.045h26.598a6.044 6.044 0 0 0 6.045-6.045v-7.108l1.356-1.355-1.282-1.283-.074-.073v-17.989h-38.689v23.43l-.146.146.146.147Z" clip-rule="evenodd"/></g><path stroke="#C9C9C9" stroke-width="2.418" d="M600.709 656.704c-31.384 0-56.825-25.441-56.825-56.824 0-31.384 25.441-56.825 56.825-56.825 31.383 0 56.824 25.441 56.824 56.825 0 31.383-25.441 56.824-56.824 56.824Z"/></g><defs><linearGradient id="a" x1="554.061" x2="-.48" y1=".083" y2=".087" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="b" x1="796.912" x2="404.507" y1="599.963" y2="599.965" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="c" x1="600.792" x2="600.794" y1="403.677" y2="796.082" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="d" x1="404.85" x2="796.972" y1="403.903" y2="796.02" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><clipPath id="e"><path fill="#fff" d="M581.364 580.535h38.689v38.689h-38.689z"/></clipPath></defs></svg>"##;

static PLACEHOLDER: LazyLock<Arc<Image>> =
    LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Svg, PLACEHOLDER_SVG.as_bytes().to_vec())));

/// The image panel: the placeholder covering a muted box, dimmed to near black in dark mode
/// like shadcn's `dark:brightness-[0.2] dark:grayscale`.
fn placeholder(cx: &App) -> Div {
    let theme = cx.theme();
    let dark = theme.background.l < 0.5;
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(theme.muted)
        .flex()
        .items_center()
        .justify_center()
        // `object-cover` of a square image into a tall panel: a square as tall as the panel,
        // centered, its sides cut off.
        .child(
            div()
                .relative()
                .flex_none()
                .h_full()
                .aspect_ratio(1.0)
                // Absolute, so the image's own large size never sizes the box.
                .child(img(PLACEHOLDER.clone()).absolute().inset_0().size_full().object_fit(ObjectFit::Fill)),
        )
        .when(dark, |this| this.child(div().absolute().inset_0().bg(gpui::black().opacity(0.8))))
}
