//! Terminal
//!
//! `Language::Bash` colors commands, flags, variables and comments.
//! @order 2

use gpui::{div, prelude::*, px};

use crate::ui::code_block::{CodeBlock, Language};

const CODE: &str = r#"# Install the CLI, then add a component to your app.
cargo install hyuskui --locked
cargo hyuskui add code-block
echo "Installed in $PWD/src/ui""#;

pub fn code_block_terminal() -> impl IntoElement {
    div().w(px(620.0)).child(CodeBlock::new("install", CODE).language(Language::Bash))
}
