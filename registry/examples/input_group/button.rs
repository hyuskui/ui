//! Button
//!
//! Small buttons work as addons, for actions such as copying the value, a site's details or
//! running a search.
//! @order 7

use std::time::Duration;

use gpui::{div, prelude::*, px, App, ClipboardItem, FontWeight, Hsla, Stateful, Div, Window};

use crate::icons::{icon, CHECK, COPY, INFO, STAR};
use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

const URL: &str = "https://x.com/shadcn";

/// shadcn's `InputGroupButton`: 24px tall with 14px medium text and 7px corners, ghost unless
/// it is `secondary`. An addon holding one pulls in 4.8px toward the group's edge.
fn group_button(id: &'static str, secondary: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (bg, hover): (Hsla, Hsla) = if secondary {
        (theme.secondary, theme.secondary.blend(theme.foreground.opacity(0.05)))
    } else {
        (gpui::transparent_black(), theme.muted)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .h(px(24.))
        .min_w(px(24.))
        .rounded(theme.radius - px(3.))
        .bg(bg)
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.foreground)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
}

pub fn input_group_button(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let url = window.use_keyed_state("input-group-button-url", cx, |_, cx| TextInput::new(cx).placeholder(URL).bare());
    let secure = window.use_keyed_state("input-group-button-secure", cx, |_, cx| TextInput::new(cx).bare());
    let search = window.use_keyed_state("input-group-button-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Type to search...").bare()
    });
    let copied = window.use_keyed_state("input-group-button-copied", cx, |_, _| false);
    let favorite = window.use_keyed_state("input-group-button-favorite", cx, |_, _| false);
    let theme = cx.theme();
    let (fg, muted, blue) = (theme.foreground, theme.muted_foreground, gpui::rgb(0x155dfc).into());
    let is_copied = *copied.read(cx);
    let is_favorite = *favorite.read(cx);

    let copy = group_button("input-group-button-copy", false, cx)
        .child(icon(if is_copied { CHECK } else { COPY }).size(px(14.)).text_color(fg))
        .on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(URL.to_string()));
            copied.update(cx, |copied, cx| {
                *copied = true;
                cx.notify();
                cx.spawn(async move |copied, cx| {
                    cx.background_executor().timer(Duration::from_secs(2)).await;
                    copied
                        .update(cx, |copied, cx| {
                            *copied = false;
                            cx.notify();
                        })
                        .ok();
                })
                .detach();
            });
        });
    let star: Hsla = if is_favorite { blue } else { fg };
    let favorite_button = group_button("input-group-button-favorite", false, cx)
        .child(icon(STAR).size(px(14.)).text_color(star))
        .on_click(move |_, _, cx| {
            favorite.update(cx, |favorite, cx| {
                *favorite = !*favorite;
                cx.notify();
            })
        });

    div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap_6()
        .child(InputGroup::new(url).trailing(div().mr(px(-4.8)).child(copy)))
        .child(
            // shadcn rounds this one fully (`[--radius:9999px]`).
            InputGroup::new(secure)
                .leading(
                    div()
                        .ml(px(-4.8))
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            group_button("input-group-button-info", true, cx)
                                .rounded_full()
                                .child(icon(INFO).size(px(14.)).text_color(fg)),
                        )
                        .child(div().text_color(muted).child("https://")),
                )
                .trailing(div().mr(px(-4.8)).child(favorite_button.rounded_full())),
        )
        .child(
            InputGroup::new(search)
                .trailing(div().mr(px(-4.8)).child(group_button("input-group-button-go", true, cx).px(px(6.)).child("Search"))),
        )
}
