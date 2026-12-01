//! signup-03
//!
//! A signup page with a muted background color.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, SharedString, TextRun, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonStyle};
use crate::ui::card::{Card, CardStyle};
use crate::ui::field::{Field, FieldStyle};
use crate::ui::input::{InputStyle, TextInput};
use crate::icons::GALLERY_VERTICAL_END;

/// A signup page with a muted background color. Inputs live in keyed state; wire submit to your
/// auth.
#[derive(Default)]
pub struct Signup03;

impl Render for Signup03 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let input = |id: &'static str, placeholder: &'static str, password: bool, window: &mut Window, cx: &mut Context<Self>| -> Entity<TextInput> {
            window.use_keyed_state(id, cx, move |_, cx| {
                let input = TextInput::new(cx).style(InputStyle::NewYork).placeholder(placeholder);
                if password { input.password() } else { input }
            })
        };
        let name = input("name", "John Doe", false, window, cx);
        let email = input("email", "m@example.com", false, window, cx);
        let password = input("password", "", true, window, cx);
        let confirm = input("confirm-password", "", true, window, cx);
        let theme = cx.theme().clone();
        let field = || Field::new().style(FieldStyle::NewYork);
        let md = window.viewport_size().width >= px(768.0);

        // `CardHeader className="text-center"` with a 20px title.
        let header = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .text_center()
            .child(div().text_xl().line_height(px(28.0)).font_weight(FontWeight::SEMIBOLD).child("Create your account"))
            .child(
                div()
                    .text_sm()
                    .line_height(px(20.0))
                    .text_color(theme.muted_foreground)
                    .child("Enter your email below to create your account"),
            );
        // `FieldGroup`: 28px between fields.
        let form = div()
            .flex()
            .flex_col()
            .gap(px(28.0))
            .child(field().label("Full Name").child(name))
            .child(field().label("Email").child(email))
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
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(Button::new("submit", "Create Account").style(ButtonStyle::NewYork))
                    .child(description(&[("Already have an account? ", false), ("Sign in", true)], window, cx)),
            );

        let page = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p(px(if md { 40.0 } else { 24.0 }))
            .bg(theme.muted)
            .text_color(theme.foreground)
            .child(
                div()
                    .w_full()
                    .max_w(px(384.0))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(div().flex().justify_center().child(brand(cx)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_6()
                            .child(Card::new().style(CardStyle::NewYork).child(div().flex().flex_col().gap_6().child(header).child(form)))
                            .child(div().px_6().child(description(
                                &[
                                    ("By clicking continue, you agree to our ", false),
                                    ("Terms of Service", true),
                                    (" and ", false),
                                    ("Privacy Policy", true),
                                    (".", false),
                                ], window, cx,
                            ))),
                    ),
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

/// The Acme mark: a 24px primary tile with the gallery icon, then the name in 16px medium.
fn brand(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_base()
        .line_height(px(24.0))
        .font_weight(FontWeight::MEDIUM)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded(theme.radius_md())
                .bg(theme.primary)
                .child(svg().data(GALLERY_VERTICAL_END).size(px(16.0)).text_color(theme.primary_foreground)),
        )
        .child("Acme Inc.")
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
