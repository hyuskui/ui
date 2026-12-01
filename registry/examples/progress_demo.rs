use std::time::Duration;

use gpui::{div, prelude::*, px, Context, Task, Window};

use crate::ui::progress::Progress;

/// shadcn's demo mounts at 13% and jumps to 66% after half a second, to show the transition.
const DELAY: Duration = Duration::from_millis(500);

pub struct ProgressDemo {
    value: f32,
    timer: Option<Task<()>>,
}

// Starts at 13%, so `Default` is written out instead of derived.
impl Default for ProgressDemo {
    fn default() -> Self {
        Self { value: 13.0, timer: None }
    }
}

impl Render for ProgressDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.timer.is_none() {
            self.timer = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(DELAY).await;
                this.update(cx, |this, cx| {
                    this.value = 66.0;
                    cx.notify();
                })
                .ok();
            }));
        }
        // shadcn's `w-[60%]` of its 560px preview.
        div().w(px(336.0)).child(Progress::new(self.value).id("progress-demo"))
    }
}
