//! Nested
//!
//! A drawer can open another from its footer. Each parent stays mounted behind the one in front
//! and ignores close requests until it is gone.
//! @order 3
//! @height 288

use gpui::{div, prelude::*, AnyElement, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::drawer::{Drawer, DrawerSide, DrawerStyle};

const LEVELS: [(&str, &str, Option<&str>); 4] = [
    ("Drawer", "Open another drawer from the same direction.", Some("Open Nested Drawer")),
    ("Nested Drawer", "The parent drawer stays mounted behind this one.", Some("Open Third Drawer")),
    ("Third Drawer", "Two drawers are stacked behind this one.", Some("Open Fourth Drawer")),
    ("Fourth Drawer", "This is the frontmost drawer in the stack.", None),
];

#[derive(Default)]
pub struct DrawerNested {
    /// How many drawers are open, from the first.
    depth: usize,
}

impl DrawerNested {
    fn drawer(&self, level: usize, cx: &mut Context<Self>) -> AnyElement {
        let (title, description, next) = LEVELS[level];
        let inner = (level + 1 < LEVELS.len()).then(|| self.drawer(level + 1, cx));
        let muted = cx.theme().muted;

        Drawer::new(("drawer-nested", level), self.depth > level)
            .style(DrawerStyle::Rhea)
            .side(DrawerSide::Right)
            // The drawer behind steps back while one is open in front, and only the first adds
            // a backdrop.
            .covered(self.depth > level + 1)
            .nested(level > 0)
            .when(level == 0, |this| {
                this.trigger(Button::new("drawer-nested-trigger", "Open Drawer").variant(ButtonVariant::Secondary))
            })
            .title(title)
            .description(description)
            .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                // A click on a drawer in front lands outside this one; only the front one closes.
                if !*open && this.depth > level + 1 {
                    return;
                }
                this.depth = if *open { level + 1 } else { level };
                cx.notify();
            }))
            .child(div().size_full().bg(muted))
            .footer(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when_some(next, |this, next| {
                        this.child(
                            Button::new(("drawer-nested-open", level), next)
                                .variant(ButtonVariant::Outline)
                                .rounded_full()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.depth = level + 2;
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        Button::new(("drawer-nested-close", level), "Close")
                            .variant(ButtonVariant::Outline)
                            .rounded_full()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.depth = level;
                                cx.notify();
                            })),
                    )
                    .children(inner),
            )
            .into_any_element()
    }
}

impl Render for DrawerNested {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawer(0, cx)
    }
}
