use gpui::{div, prelude::*};

use crate::ui::alert::{Alert, AlertVariant};

pub fn alert_demo() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            Alert::new("Update available")
                .description("hyuskui 0.2 adds Tabs and Avatar. Run `cargo hyuskui diff` to see changes."),
        )
        .child(
            Alert::new("Build failed")
                .description("The GPU process exited unexpectedly.")
                .variant(AlertVariant::Destructive),
        )
}
