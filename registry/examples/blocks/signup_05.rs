//! signup-05
//!
//! A simple signup form with social providers.
//! @order 5

use gpui::{div, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, Hsla, SharedString, TextRun, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonStyle, ButtonVariant};
use crate::ui::field::{Field, FieldStyle};
use crate::ui::input::{InputStyle, TextInput};
use crate::icons::{APPLE, GALLERY_VERTICAL_END, GOOGLE};

/// A simple signup form with social providers. The input lives in keyed state; wire submit to
/// your auth.
#[derive(Default)]
pub struct Signup05;

impl Render for Signup05 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let email: Entity<TextInput> = window.use_keyed_state("email", cx, |_, cx| {
            TextInput::new(cx).style(InputStyle::NewYork).placeholder("m@example.com")
        });
        let theme = cx.theme().clone();
        let width = window.viewport_size().width;
        let (sm, md) = (width >= px(640.0), width >= px(768.0));
        let social = |id: &'static str, label: &'static str, icon: &'static [u8]| {
            div().flex_1().min_w_0().child(
                Button::new(id, label)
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
                    // The mark alone; the name is only for screen readers (`sr-only`).
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(32.0))
                            .rounded(theme.radius_md())
                            .child(svg().data(GALLERY_VERTICAL_END).size(px(24.0)).text_color(theme.foreground)),
                    )
                    .child(div().text_xl().line_height(px(28.0)).font_weight(FontWeight::BOLD).child("Welcome to Acme Inc."))
                    .child(description(&[("Already have an account? ", false), ("Sign in", true)], window, cx)),
            )
            .child(Field::new().style(FieldStyle::NewYork).label("Email").child(email))
            .child(Button::new("submit", "Create Account").style(ButtonStyle::NewYork))
            .child(separator("Or", theme.background, cx))
            .child(
                div()
                    .flex()
                    .when(!sm, |this| this.flex_col())
                    .gap_4()
                    .child(social("apple", "Continue with Apple", APPLE))
                    .child(social("google", "Continue with Google", GOOGLE)),
            );

        let page = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p(px(if md { 40.0 } else { 24.0 }))
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .w_full()
                    .max_w(px(384.0))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(form)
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
