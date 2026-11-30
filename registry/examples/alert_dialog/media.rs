//! Media
//!
//! `media` puts an icon or image in a muted tile beside the title. The icon here is Lucide's
//! circle-plus, drawn as a path.
//! @order 3

use gpui::{
    canvas, point, prelude::*, px, Bounds, Context, Hsla, LineCap, LineJoin, PathBuilder, PathStyle,
    Pixels, StrokeOptions, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::alert_dialog::AlertDialog;
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogMedia {
    open: bool,
}

impl Render for AlertDialogMedia {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-media", self.open, "Share this project?")
            .trigger(Button::new("alert-dialog-media-trigger", "Share Project").variant(ButtonVariant::Outline))
            .media(circle_plus(cx.theme().foreground))
            .description("Anyone with the link will be able to view and edit this project.")
            .action_label("Share")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}

/// Lucide's circle-plus at 24px: a circle with a plus inside, in 2px round strokes.
fn circle_plus(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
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
            path.move_to(at(8.0, 12.0));
            path.line_to(at(16.0, 12.0));
            path.move_to(at(12.0, 8.0));
            path.line_to(at(12.0, 16.0));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(24.0))
}
