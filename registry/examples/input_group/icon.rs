//! Icon
//!
//! Any element can be an addon, including icons drawn as paths. Addons use the muted color.
//! @order 2

use gpui::{
    canvas, div, point, prelude::*, px, rgb, App, Hsla, LineCap, LineJoin, PathBuilder, PathStyle,
    StrokeOptions, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;

pub fn input_group_icon(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let search = window.use_keyed_state("input-group-icon-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Search...").bare()
    });
    let card = window.use_keyed_state("input-group-icon-card", cx, |_, cx| {
        TextInput::new(cx).placeholder("Card number").bare()
    });
    let email = window.use_keyed_state("input-group-icon-email", cx, |_, cx| {
        TextInput::new(cx).default_value("jordan@example.com").bare()
    });
    let muted = cx.theme().muted_foreground;
    let success: Hsla = rgb(0x16a34a).into();

    div()
        .w(px(360.))
        .flex()
        .flex_col()
        .gap_4()
        .child(InputGroup::new(search).leading(icon(SEARCH, muted)))
        .child(InputGroup::new(card).leading(icon(CREDIT_CARD, muted)))
        .child(InputGroup::new(email).trailing(icon(CHECK, success)))
}

enum Stroke {
    Circle(f32, f32, f32),
    Line(&'static [(f32, f32)]),
}

const SEARCH: &[Stroke] = &[
    Stroke::Circle(11.0, 11.0, 8.0),
    Stroke::Line(&[(21.0, 21.0), (16.65, 16.65)]),
];
const CREDIT_CARD: &[Stroke] = &[
    Stroke::Line(&[(2.0, 5.0), (22.0, 5.0), (22.0, 19.0), (2.0, 19.0), (2.0, 5.0)]),
    Stroke::Line(&[(2.0, 10.0), (22.0, 10.0)]),
];
const CHECK: &[Stroke] = &[Stroke::Line(&[(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)])];

/// A 16px Lucide icon, drawn from its strokes on the 24x24 grid.
fn icon(strokes: &'static [Stroke], color: Hsla) -> impl IntoElement {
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
            for stroke in strokes {
                match *stroke {
                    Stroke::Circle(x, y, r) => {
                        let radii = point(unit * r, unit * r);
                        path.move_to(at(x - r, y));
                        path.arc_to(radii, px(0.0), false, true, at(x + r, y));
                        path.arc_to(radii, px(0.0), false, true, at(x - r, y));
                        path.close();
                    }
                    Stroke::Line(points) => {
                        path.move_to(at(points[0].0, points[0].1));
                        for &(x, y) in &points[1..] {
                            path.line_to(at(x, y));
                        }
                    }
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_4()
    .flex_none()
}
