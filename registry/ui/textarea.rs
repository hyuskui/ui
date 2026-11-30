use gpui::Context;

use crate::ui::input::TextInput;

/// A multi-line text field. It is a `TextInput` in multi-line mode, so it shares the input's
/// editing, IME and clipboard support, its `InputEvent`s and its `text()` / `set_text()` API:
///
/// ```ignore
/// let message = cx.new(|cx| Textarea::new(cx).placeholder("Type your message here."));
/// ```
pub struct Textarea;

impl Textarea {
    /// Three rows tall by default; it grows as the text wraps. Enter inserts a newline.
    pub fn new(cx: &mut Context<TextInput>) -> TextInput {
        TextInput::new(cx).multi_line(3)
    }
}
