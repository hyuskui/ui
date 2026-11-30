use gpui::{prelude::*, Context, Window};

use crate::ui::alert_dialog::AlertDialog;
use crate::ui::button::{Button, ButtonVariant};

#[derive(Default)]
pub struct DeleteProjectView {
    open: bool,
}

impl Render for DeleteProjectView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AlertDialog::new("delete-project", self.open, "Delete this project?")
            .trigger(Button::new("delete-trigger", "Delete project").variant(ButtonVariant::Outline))
            .description(
                "This permanently deletes the project and its deployments. You can't undo this.",
            )
            .action_label("Delete")
            .destructive(true)
            .on_action(|_, _, _| println!("project deleted"))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
