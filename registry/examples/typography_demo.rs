use gpui::{div, prelude::*, px};

use crate::ui::typography::Typography;

pub fn typography_demo() -> impl IntoElement {
    div()
        .flex()
        .gap(px(40.0))
        .child(
            div()
                .w(px(330.0))
                .flex()
                .flex_col()
                .gap_2()
                .child(Typography::h1("The Joke Tax"))
                .child(Typography::lead("A king with a very bad idea."))
                .child(Typography::h2("The King's Plan"))
                .child(Typography::p(
                    "The king thought long and hard, then came up with a plan: tax every joke.",
                ))
                .child(Typography::blockquote("\"Everyone enjoys a good joke,\" he said.")),
        )
        .child(
            div()
                .w(px(270.0))
                .flex()
                .flex_col()
                .gap_2()
                .child(Typography::h3("The Joke Tax"))
                .child(Typography::h4("Jokes went quiet"))
                .child(Typography::list(["1st level: 5 gold", "2nd level: 10 gold"]))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(Typography::small("Run"))
                        .child(Typography::inline_code("cargo hyuskui add typography")),
                )
                .child(Typography::large("Are you absolutely sure?"))
                .child(Typography::muted("Enter your email address.")),
        )
}
