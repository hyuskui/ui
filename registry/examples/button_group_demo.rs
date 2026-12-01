use gpui::{prelude::*, px, svg, Context, Hsla, Svg, Window};

use crate::icons::{
    ARCHIVE, ARROW_LEFT, CALENDAR_PLUS, CLOCK, ELLIPSIS, LIST_FILTER, MAIL_CHECK, TAG, TRASH_2,
};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem, Submenu};
use crate::ui::popover::Align;

const LABELS: [&str; 3] = ["Personal", "Work", "Other"];

pub struct ButtonGroupDemo {
    open: bool,
    /// Index into `LABELS`.
    label: usize,
}

impl Default for ButtonGroupDemo {
    fn default() -> Self {
        Self { open: false, label: 0 }
    }
}

impl Render for ButtonGroupDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, muted_fg, destructive) = (theme.foreground, theme.muted_foreground, theme.destructive);
        let item_icon = move |data: &'static [u8]| icon(data, muted_fg);

        let mut labels = Submenu::new("Label As...").icon(item_icon(TAG));
        for (ix, label) in LABELS.into_iter().enumerate() {
            labels = labels.item(MenuItem::new(label).radio(self.label == ix).on_select(cx.listener(
                move |this, _, _, cx| {
                    this.label = ix;
                    cx.notify();
                },
            )));
        }
        let open = self.open;
        let on_open = cx.listener(|this, open: &bool, _, cx| {
            this.open = *open;
            cx.notify();
        });
        let more = GroupButton::new("").icon_only().leading(icon(ELLIPSIS, fg)).wrap(move |button| {
            DropdownMenu::new("more-options", open)
                .align(Align::End)
                .width(px(160.0))
                .trigger(button)
                .on_open_change(on_open)
                .item(MenuItem::new("Mark as Read").icon(item_icon(MAIL_CHECK)))
                .item(MenuItem::new("Archive").icon(item_icon(ARCHIVE)))
                .separator()
                .item(MenuItem::new("Snooze").icon(item_icon(CLOCK)))
                .item(MenuItem::new("Add to Calendar").icon(item_icon(CALENDAR_PLUS)))
                .item(MenuItem::new("Add to List").icon(item_icon(LIST_FILTER)))
                .submenu(labels)
                .separator()
                .item(MenuItem::new("Trash").icon(icon(TRASH_2, destructive)).destructive(true))
                .into_any_element()
        });

        ButtonGroup::new("demo")
            .group(ButtonGroup::new("back").child(GroupButton::new("").icon_only().leading(icon(ARROW_LEFT, fg))))
            .group(
                ButtonGroup::new("actions")
                    .child(GroupButton::new("Archive"))
                    .child(GroupButton::new("Report")),
            )
            .group(ButtonGroup::new("snooze").child(GroupButton::new("Snooze")).child(more))
    }
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
