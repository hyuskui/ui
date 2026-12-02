use gpui::{div, prelude::*, px};

use crate::ui::code_block::CodeBlock;

const CODE: &str = r#"#[derive(IntoElement)]
pub struct Greeting {
    name: SharedString,
}

impl RenderOnce for Greeting {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().child(format!("Hello, {}!", self.name))
    }
}"#;

pub fn code_block_demo() -> impl IntoElement {
    div().w_full().max_w(px(620.0)).child(
        CodeBlock::new("greeting", CODE)
            .filename("src/greeting.rs")
            .line_numbers(true),
    )
}
