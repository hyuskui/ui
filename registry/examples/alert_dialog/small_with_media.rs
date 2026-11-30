//! Small with Media
//!
//! With `AlertDialogSize::Sm` the media tile sits centered above the title.
//! @order 4

use gpui::{
    canvas, point, prelude::*, px, Bounds, Context, Hsla, LineCap, LineJoin, PathBuilder, PathStyle,
    Pixels, StrokeOptions, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::alert_dialog::{AlertDialog, AlertDialogSize};
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogSmallWithMedia {
    open: bool,
}

impl Render for AlertDialogSmallWithMedia {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-small-media", self.open, "Allow accessory to connect?")
            .trigger(
                Button::new("alert-dialog-small-media-trigger", "Show Dialog").variant(ButtonVariant::Outline),
            )
            .size(AlertDialogSize::Sm)
            .media(bluetooth(cx.theme().foreground))
            .description("Do you want to allow the USB accessory to connect to this device?")
            .cancel_label("Don't allow")
            .action_label("Allow")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}

/// Lucide's bluetooth rune at 24px, in 2px round strokes.
fn bluetooth(color: Hsla) -> impl IntoElement {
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
            path.move_to(at(7.0, 7.0));
            for (x, y) in [(17.0, 17.0), (12.0, 22.0), (12.0, 2.0), (17.0, 7.0), (7.0, 17.0)] {
                path.line_to(at(x, y));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(24.0))
}
