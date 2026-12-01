//! A searchable list of actions, like shadcn/ui's `Command` (cmdk). Typing filters the groups,
//! Up/Down move the highlight, Enter runs the highlighted item.
//!
//! Inline: `Command::new("palette").placeholder("Type a command...").group(...)`.
//! As a palette over the page, wrap it in [`CommandDialog`]:
//!
//! ```ignore
//! CommandDialog::new("palette-dialog", self.open, Command::new("palette").group(...))
//!     .on_open_change(cx.listener(|this, open: &bool, _, cx| {
//!         this.open = *open;
//!         cx.notify();
//!     }))
//! ```

use std::rc::Rc;

use gpui::{
    div, prelude::*, px, svg, AnyElement, App, ElementId, Entity, EntityInputHandler, Focusable, FontWeight, Hsla,
    Pixels, ScrollHandle, SharedString, Subscription, Window,
};

use crate::icons::{ARROW_BIG_UP, CHECK, CHEVRON_UP, COMMAND, DELETE, OPTION, SEARCH};
use crate::theme::ActiveTheme;
use crate::ui::dialog::Modal;
use crate::ui::input::{InputEvent, TextInput};

/// A shortcut hint in 12px text spaced like `tracking-widest` (0.1em). Geist has no glyphs for
/// the modifier symbols, so they are drawn as 12px icons.
fn shortcut_hint(keys: &str, color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(1.2))
        .text_xs()
        .text_color(color)
        .children(keys.chars().map(|ch| {
            let symbol = match ch {
                '⌘' => Some(COMMAND),
                '⇧' => Some(ARROW_BIG_UP),
                '⌥' => Some(OPTION),
                '⌃' => Some(CHEVRON_UP),
                '⌫' => Some(DELETE),
                _ => None,
            };
            match symbol {
                Some(data) => svg().data(data).size(px(12.0)).text_color(color).into_any_element(),
                None => div().child(ch.to_string()).into_any_element(),
            }
        }))
}

/// Row heights of shadcn's nova command list.
const ITEM: Pixels = px(32.0);
const HEADING: Pixels = px(28.0);
const GROUP_PADDING: Pixels = px(4.0);
const SEPARATOR: Pixels = px(1.0);

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// One row. Enter or a click runs `on_select` with the item's value.
pub struct CommandItem {
    value: SharedString,
    label: SharedString,
    keywords: Vec<SharedString>,
    icon: Option<&'static [u8]>,
    shortcut: Option<SharedString>,
    checked: bool,
    disabled: bool,
    on_select: Option<SelectHandler>,
}

impl CommandItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            value: label.clone(),
            label,
            keywords: Vec::new(),
            icon: None,
            shortcut: None,
            checked: false,
            disabled: false,
            on_select: None,
        }
    }

    /// What `on_select` receives. Defaults to the label.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Extra words the search matches, e.g. "preferences" for "Settings".
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }

    /// A 24x24 SVG (for example a Lucide icon), drawn at 16px before the label.
    pub fn icon(mut self, svg: &'static [u8]) -> Self {
        self.icon = Some(svg);
        self
    }

    /// Right-aligned hint such as "Ctrl+P". Display only: bind the keys in your app.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Draws a check mark on the right, for lists that show the current choice.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.label.to_lowercase().contains(query)
            || self.keywords.iter().any(|k| k.to_lowercase().contains(query))
    }
}

/// Items under an optional heading. Groups with no matches are hidden, and a separator is
/// drawn between the visible ones.
pub struct CommandGroup {
    heading: Option<SharedString>,
    items: Vec<CommandItem>,
}

impl CommandGroup {
    pub fn new(heading: impl Into<SharedString>) -> Self {
        Self {
            heading: Some(heading.into()),
            items: Vec::new(),
        }
    }

    pub fn untitled() -> Self {
        Self {
            heading: None,
            items: Vec::new(),
        }
    }

    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// The search box and filtered list.
#[derive(IntoElement)]
pub struct Command {
    id: ElementId,
    placeholder: SharedString,
    empty: SharedString,
    groups: Vec<CommandGroup>,
    max_height: Pixels,
    auto_focus: bool,
    bordered: bool,
    in_dialog: bool,
}

/// Not controlled, unlike most hyuskui components: the search box has to be a `TextInput`
/// entity, and the highlight is transient. Both live as long as the command is rendered, so a
/// command inside a closed popover or dialog starts fresh next time, as cmdk does on unmount.
struct CommandState {
    input: Entity<TextInput>,
    query: SharedString,
    /// Index into the visible items.
    highlighted: Option<usize>,
    scroll: ScrollHandle,
    _input_changes: Subscription,
}

impl Command {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            placeholder: "Type a command or search...".into(),
            empty: "No results found.".into(),
            groups: Vec::new(),
            max_height: px(288.0),
            auto_focus: false,
            bordered: false,
            in_dialog: false,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shown when nothing matches the search.
    pub fn empty(mut self, empty: impl Into<SharedString>) -> Self {
        self.empty = empty.into();
        self
    }

    pub fn group(mut self, group: CommandGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// A 1px border around the command, for one placed inline on a page.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// The list scrolls past this height (288px by default, shadcn's `max-h-72`).
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = height.into();
        self
    }

    /// Focus the search box when the command appears. Popovers and modals focus their own
    /// panel two frames after opening (deferred content joins the dispatch tree late), so this
    /// waits one frame longer to win.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }
}

impl RenderOnce for Command {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (placeholder, auto_focus) = (self.placeholder, self.auto_focus);
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let input = cx.new(|cx| TextInput::new(cx).bare().placeholder(placeholder));
            let input_changes = cx.subscribe(&input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change(_)) {
                    cx.notify();
                }
            });
            if auto_focus {
                let focus = input.focus_handle(cx);
                window.on_next_frame(move |window, _| {
                    window.on_next_frame(move |window, _| {
                        window.on_next_frame(move |window, cx| window.focus(&focus, cx));
                    });
                });
            }
            CommandState {
                input,
                query: SharedString::default(),
                highlighted: None,
                scroll: ScrollHandle::new(),
                _input_changes: input_changes,
            }
        });

        let input = state.read(cx).input.clone();
        let query = input.read(cx).text();
        let needle = query.trim().to_lowercase();

        // Groups with no matches drop out; the rest keep their order.
        let groups: Vec<(Option<SharedString>, Vec<CommandItem>)> = self
            .groups
            .into_iter()
            .filter_map(|group| {
                let items: Vec<_> = group.items.into_iter().filter(|item| item.matches(&needle)).collect();
                (!items.is_empty()).then_some((group.heading, items))
            })
            .collect();

        // Each visible item's place in the list, from the top of the scrolled content, so the
        // keyboard can scroll it into view: groups pad by 4px, headings are 28px, items 32px
        // and a separator 1px.
        let mut tops: Vec<Pixels> = Vec::new();
        let mut y = px(0.0);
        for (ix, (heading, items)) in groups.iter().enumerate() {
            if ix > 0 {
                y += SEPARATOR;
            }
            y += GROUP_PADDING;
            if heading.is_some() {
                y += HEADING;
            }
            for _ in items {
                tops.push(y);
                y += ITEM;
            }
            y += GROUP_PADDING;
        }

        // Per visible item: whether the keyboard can land on it, its value and its handler.
        let items: Vec<(bool, SharedString, Option<SelectHandler>)> = groups
            .iter()
            .flat_map(|(_, items)| items.iter())
            .map(|item| (!item.disabled, item.value.clone(), item.on_select.clone()))
            .collect();
        let first_enabled = items.iter().position(|(enabled, _, _)| *enabled);

        let max_height = self.max_height;
        let (highlighted, scroll) = state.update(cx, |state, _| {
            // Like cmdk, a new search highlights the first match.
            if state.query != query {
                state.query = query.clone();
                state.highlighted = first_enabled;
                state.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
            }
            if state.highlighted.is_none_or(|ix| ix >= items.len()) {
                state.highlighted = first_enabled;
            }
            (state.highlighted, state.scroll.clone())
        });

        let items = Rc::new(items);
        let tops = Rc::new(tops);
        let on_key = {
            let (state, input, items, tops) = (state.clone(), input.clone(), items.clone(), tops.clone());
            move |event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut App| {
                // Keys typed mid-composition belong to the IME: Enter commits Korean or Japanese text.
                if input
                    .update(cx, |input, cx| input.marked_text_range(window, cx))
                    .is_some()
                {
                    return;
                }
                let current = state.read(cx).highlighted;
                match event.keystroke.key.as_str() {
                    "up" | "down" => {
                        let enabled = items.iter().enumerate().filter(|(_, (on, _, _))| *on).map(|(ix, _)| ix);
                        let next = if event.keystroke.key == "down" {
                            enabled.clone().find(|ix| current.is_none_or(|c| *ix > c))
                        } else {
                            enabled.clone().rev().find(|ix| current.is_none_or(|c| *ix < c))
                        };
                        if let Some(next) = next {
                            state.update(cx, |state, cx| {
                                state.highlighted = Some(next);
                                // Keep the row in view, with its group's padding.
                                let (top, bottom) = (tops[next], tops[next] + ITEM);
                                let offset = -state.scroll.offset().y;
                                if top - GROUP_PADDING < offset {
                                    state
                                        .scroll
                                        .set_offset(gpui::point(px(0.0), -(top - GROUP_PADDING).max(px(0.0))));
                                } else if bottom + GROUP_PADDING > offset + max_height {
                                    state
                                        .scroll
                                        .set_offset(gpui::point(px(0.0), -(bottom + GROUP_PADDING - max_height)));
                                }
                                cx.notify();
                            });
                        }
                    }
                    "enter" => {
                        let target = current
                            .and_then(|ix| items.get(ix))
                            .filter(|(enabled, _, _)| *enabled)
                            .and_then(|(_, value, handler)| Some((value.clone(), handler.clone()?)));
                        if let Some((value, handler)) = target {
                            handler(&value, window, cx);
                        }
                    }
                    _ => return,
                }
                // The search box would otherwise move its cursor or emit Submit.
                cx.stop_propagation();
            }
        };

        let theme = cx.theme();
        let (muted, muted_fg, border, fg) = (theme.muted, theme.muted_foreground, theme.border, theme.foreground);
        let has_rows = !groups.is_empty();
        // Rows are `rounded-sm`, and `rounded-lg` in a dialog.
        let item_radius = if self.in_dialog {
            theme.radius_lg()
        } else {
            theme.radius_sm()
        };

        let mut item_ix = 0;
        let mut children: Vec<AnyElement> = Vec::new();
        for (group_ix, (heading, group_items)) in groups.into_iter().enumerate() {
            if group_ix > 0 {
                children.push(div().mx(px(-4.0)).h(SEPARATOR).bg(border).into_any_element());
            }
            let rows = group_items.into_iter().map(|item| {
                let ix = item_ix;
                item_ix += 1;
                // shadcn's `data-selected`: the highlighted row, in muted with foreground text.
                let active = highlighted == Some(ix) && !item.disabled;
                let disabled = item.disabled;
                let hover_state = state.clone();
                div()
                    .id(("command-item", ix))
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(ITEM)
                    .px_2()
                    .rounded(item_radius)
                    .text_sm()
                    .text_color(fg)
                    .when(active, |this| this.bg(muted))
                    .when(disabled, |this| this.opacity(0.5))
                    .when(!disabled, |this| {
                        let (on_select, value) = (item.on_select.clone(), item.value.clone());
                        // The pointer and the arrow keys share one highlight, as in cmdk.
                        this.on_mouse_move(move |_, _, cx| {
                            if hover_state.read(cx).highlighted != Some(ix) {
                                hover_state.update(cx, |state, cx| {
                                    state.highlighted = Some(ix);
                                    cx.notify();
                                });
                            }
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(on_select) = &on_select {
                                on_select(&value, window, cx);
                            }
                        })
                    })
                    .when_some(item.icon, |this, icon| {
                        this.child(svg().data(icon).flex_none().size(px(16.0)).text_color(fg))
                    })
                    .child(div().flex_1().min_w_0().truncate().child(item.label))
                    .when_some(item.shortcut, |this, shortcut| {
                        // `ml-auto text-xs tracking-widest`; it turns foreground on the highlighted row.
                        this.child(shortcut_hint(&shortcut, if active { fg } else { muted_fg }))
                    })
                    .when(item.checked, |this| {
                        this.child(svg().data(CHECK).flex_none().size(px(16.0)).text_color(fg))
                    })
                    .into_any_element()
            });
            let rows: Vec<AnyElement> = rows.collect();
            children.push(
                div()
                    .flex()
                    .flex_col()
                    .p_1()
                    .when_some(heading, |this, heading| {
                        this.child(
                            div()
                                .h(HEADING)
                                .flex()
                                .items_center()
                                .px_2()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(muted_fg)
                                .child(heading),
                        )
                    })
                    .children(rows)
                    .into_any_element(),
            );
        }

        // shadcn's nova command: a `rounded-xl` panel padded by 4px, the search field a 32px
        // input group tinted with input/30, and the list below it.
        div()
            .flex()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .p_1()
            .rounded(theme.radius_xl())
            .when(self.bordered, |this| this.border_1().border_color(border))
            .bg(theme.background)
            .text_color(fg)
            .text_sm()
            .line_height(px(20.0))
            .capture_key_down(on_key)
            .child(
                div().p_1().pb_0().child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(32.0))
                        .rounded(theme.radius_lg())
                        .border_1()
                        .border_color(theme.input.opacity(0.3))
                        .bg(theme.input.opacity(0.3))
                        .child(
                            div()
                                .flex_none()
                                .pl_2()
                                .child(svg().data(SEARCH).size(px(16.0)).text_color(fg).opacity(0.5)),
                        )
                        .child(div().flex_1().min_w_0().pl(px(6.0)).pr_2().text_sm().child(input)),
                ),
            )
            .child(
                div()
                    .id(self.id)
                    .max_h(max_height)
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .when(!has_rows, |this| {
                        this.child(div().py_6().text_center().text_sm().child(self.empty))
                    })
                    .children(children),
            )
    }
}

/// A [`Command`] in a modal over the page, like shadcn/ui's `CommandDialog`. The parent owns
/// `open`; Escape or a click outside asks to close. The search box is focused on open.
#[derive(IntoElement)]
pub struct CommandDialog {
    id: ElementId,
    open: bool,
    command: Command,
    trigger: Option<AnyElement>,
    on_open_change: Option<OpenChangeHandler>,
}

impl CommandDialog {
    pub fn new(id: impl Into<ElementId>, open: bool, command: Command) -> Self {
        Self {
            id: id.into(),
            open,
            command,
            trigger: None,
            on_open_change: None,
        }
    }

    /// Clicking this element asks the parent to open the dialog.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CommandDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut command = self.command.auto_focus(true);
        command.in_dialog = true;
        // shadcn's command dialog: a 384px `rounded-xl` panel with a 1px ring of foreground/10,
        // its top a third of the way down the window (`top-1/3`).
        let panel = div()
            .w(px(384.0))
            .rounded(theme.radius_xl())
            .bg(theme.background)
            .shadow(vec![gpui::BoxShadow {
                color: theme.foreground.opacity(0.1),
                offset: gpui::point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(1.0),
                inset: false,
            }])
            .child(command);
        // The modal centers its panel, so a window-tall frame holds the dialog a third of the
        // way down; a press on the frame around it still closes, like a press on the backdrop.
        let height = window.viewport_size().height;
        let close = self.on_open_change.clone();
        let frame = div()
            .h(height)
            .flex()
            .flex_col()
            .items_center()
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                if let Some(close) = &close {
                    close(&false, window, cx);
                }
            })
            .child(
                div()
                    .mt(height / 3.0)
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(panel),
            );

        Modal::new(self.id, self.open)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(self.on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .panel(frame)
    }
}
