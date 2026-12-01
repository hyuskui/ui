//! login-03
//!
//! A login page with a muted background color.
//! @order 3

use gpui::{
    div, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, Pixels, SharedString, TextRun,
    Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonStyle, ButtonVariant};
use crate::ui::card::{Card, CardStyle};
use crate::ui::input::{InputStyle, TextInput};
use crate::icons::{APPLE, GALLERY_VERTICAL_END, GOOGLE};

/// Tailwind's `md` and `lg` breakpoints, against the window width.
const MD: f32 = 768.0;
const LG: f32 = 1024.0;

/// A login page with a muted background color. Inputs live in keyed state; wire submit to your auth.
#[derive(Default)]
pub struct Login03;

impl Render for Login03 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let email = input("email", "m@example.com", false, window, cx);
        let password = input("password", "", true, window, cx);
        let wide = window.viewport_size().width >= px(MD);
        let theme = cx.theme().clone();
        // The header is centered with a 20px title, so it is drawn here rather than by Card.
        let header = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .text_center()
            .child(div().text_xl().line_height(px(28.0)).font_weight(FontWeight::SEMIBOLD).child("Welcome back"))
            .child(
                div()
                    .text_sm()
                    .line_height(px(20.0))
                    .text_color(theme.muted_foreground)
                    .child("Login with your Apple or Google account"),
            );
        let form = field_group()
            .child(
                field()
                    .child(social("apple", "Login with Apple", APPLE, cx))
                    .child(social("google", "Login with Google", GOOGLE, cx)),
            )
            .child(separator("Or continue with", true, cx))
            .child(field().child(field_label("Email")).child(email))
            .child(password_field(password))
            .child(
                field()
                    .child(Button::new("submit", "Login").style(ButtonStyle::NewYork))
                    .child(description("Don't have an account? Sign up", &["Sign up"], window, cx)),
            );
        let card = Card::new().style(CardStyle::NewYork).child(
            div().flex().flex_col().gap_6().child(header).child(form),
        );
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
            .p(if wide { px(40.0) } else { px(24.0) })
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
                    .child(div().flex().flex_col().gap_6().child(card).child(terms)),
            )
    }
}

/// The company mark and name: a 24px primary tile with the logo, then "Acme Inc.".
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
