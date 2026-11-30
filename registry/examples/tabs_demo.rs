use gpui::{div, prelude::*, Context, Window};

use crate::ui::tabs::Tabs;

#[derive(Default)]
pub struct AccountView {
    tab: usize,
}

impl Render for AccountView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Tabs::new("account-tabs", self.tab)
                    .tab("Account")
                    .tab("Password")
                    .tab("Billing")
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        this.tab = *ix;
                        cx.notify();
                    })),
            )
            .child(match self.tab {
                0 => "Make changes to your account here.",
                1 => "Change your password here.",
                _ => "Manage your plan and invoices.",
            })
    }
}
