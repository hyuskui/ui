//! Language
//!
//! The language is picked from the filename's extension. Without a filename, or to override
//! it, pass `.language(Language::TypeScript)`.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::code_block::{CodeBlock, Language};

const CODE: &str = r#"import { useState } from "react";

export function Counter({ start = 0 }: { start?: number }) {
  const [count, setCount] = useState(start);
  // Clicks add one.
  return <button onClick={() => setCount(count + 1)}>Count: {count}</button>;
}"#;

pub fn code_block_language() -> impl IntoElement {
    div().w(px(620.0)).child(CodeBlock::new("counter", CODE).language(Language::TypeScript))
}
