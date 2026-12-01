//! Input Group
//!
//! For text or icons inside the border, use `InputGroup` with a `.bare()` input.
//! @order 11

use gpui::{
    canvas, div, point, prelude::*, px, App, Hsla, LineCap, LineJoin, PathBuilder, PathStyle,
    StrokeOptions, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_input_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let url = window.use_keyed_state("input-input-group-url", cx, |_, cx| {
        TextInput::new(cx).placeholder("example.com").bare()
    });
    let muted = cx.theme().muted_foreground;

    div().w(px(320.)).child(
        Field::new()
            .label("Website URL")
            .child(InputGroup::new(url).leading("https://").trailing(info_icon(muted))),
    )
}

/// Lucide's `info`, drawn on its 24x24 grid.
fn info_icon(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let unit = bounds.size.width / 24.0;
            let at = |x: f32, y: f32| point(bounds.origin.x + unit * x, bounds.origin.y + unit * y);
            let mut path = PathBuilder::stroke(unit * 2.0).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: (unit * 2.0).as_f32(),
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            }));
            let radii = point(unit * 10.0, unit * 10.0);
            path.move_to(at(2.0, 12.0));
            path.arc_to(radii, px(0.0), false, true, at(22.0, 12.0));
            path.arc_to(radii, px(0.0), false, true, at(2.0, 12.0));
            path.close();
            path.move_to(at(12.0, 16.0));
            path.line_to(at(12.0, 12.0));
            path.move_to(at(12.0, 8.0));
            path.line_to(at(12.01, 8.0));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_4()
    .flex_none()
}
