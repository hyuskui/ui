//! Destructive
//!
//! `destructive(true)` paints the action button red for an irreversible step, here with a trash
//! icon as media in a small dialog.
//! @order 5

use gpui::{
    canvas, point, prelude::*, px, Bounds, Context, Hsla, LineCap, LineJoin, PathBuilder, PathStyle,
    Pixels, StrokeOptions, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::alert_dialog::{AlertDialog, AlertDialogSize};
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct AlertDialogDestructive {
    open: bool,
}

impl Render for AlertDialogDestructive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("alert-dialog-destructive", self.open, "Delete chat?")
            .trigger(
                Button::new("alert-dialog-destructive-trigger", "Delete Chat").variant(ButtonVariant::Destructive),
            )
            .size(AlertDialogSize::Sm)
            .media(trash(cx.theme().destructive))
            .description(
                "This will permanently delete this chat conversation. View Settings to delete any \
                 memories saved during this chat.",
            )
            .action_label("Delete")
            .destructive(true)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}

/// Lucide's trash-2 at 24px with its rounded corners simplified to bevels.
fn trash(color: Hsla) -> impl IntoElement {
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
            let lines: [&[(f32, f32)]; 5] = [
                &[(3.0, 6.0), (21.0, 6.0)],
                &[(19.0, 6.0), (19.0, 20.0), (17.0, 22.0), (7.0, 22.0), (5.0, 20.0), (5.0, 6.0)],
                &[(8.0, 6.0), (8.0, 4.0), (10.0, 2.0), (14.0, 2.0), (16.0, 4.0), (16.0, 6.0)],
                &[(10.0, 11.0), (10.0, 17.0)],
                &[(14.0, 11.0), (14.0, 17.0)],
            ];
            for line in lines {
                path.move_to(at(line[0].0, line[0].1));
                for &(x, y) in &line[1..] {
                    path.line_to(at(x, y));
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(24.0))
}
