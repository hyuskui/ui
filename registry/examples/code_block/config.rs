//! Config
//!
//! TOML, JSON and YAML color keys, sections and values.
//! @order 3

use gpui::{div, prelude::*, px};

use crate::ui::code_block::CodeBlock;

const CODE: &str = r#"[package]
name = "my-app"
version = "0.1.0"
edition = "2024"

[dependencies]
# GPUI is not on crates.io yet.
gpui = { git = "https://github.com/zed-industries/zed" }"#;

pub fn code_block_config() -> impl IntoElement {
    div().w(px(620.0)).child(CodeBlock::new("cargo-toml", CODE).filename("Cargo.toml").line_numbers(true))
}
