use std::{rc::Rc, sync::Arc};

use gpui::{
    div, prelude::*, px, svg, AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight,
    Pixels, SharedString, SpringAnimation, SpringConfig, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::popover::Side;
use crate::ui::scroll_area::ScrollArea;
use crate::ui::tooltip::Tooltip;

/// Lucide's `panel-left`. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const PANEL_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/></svg>"#;

/// shadcn's `--sidebar-width` and `--sidebar-width-icon`.
const WIDTH: Pixels = px(256.0);
const WIDTH_ICON: Pixels = px(48.0);
/// The height of a group label, which slides up by as much as it fades out on collapse.
const GROUP_LABEL_HEIGHT: Pixels = px(32.0);

/// Stands in for shadcn's `transition-[width] duration-200`: critically damped (damping =
/// 2 * sqrt(stiffness)), so the width settles in ~200ms without overshooting, and a toggle
/// mid-animation turns around smoothly.
const COLLAPSE_SPRING: SpringConfig = SpringConfig::new(625.0, 50.0, 1.0);

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    /// Taller, with the icon on a filled tile: for the app switcher in the header or the
    /// account row in the footer.
    Lg,
}

/// One row of the sidebar: an icon, a label and an optional second line.
/// When the sidebar is collapsed only the icon shows, and the label moves into a tooltip.
pub struct SidebarMenuButton {
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<&'static [u8]>,
    active: bool,
    size: SidebarMenuButtonSize,
    on_click: Option<ClickHandler>,
}

impl SidebarMenuButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            active: false,
            size: SidebarMenuButtonSize::default(),
            on_click: None,
        }
    }

    /// SVG bytes, drawn at 16px and tinted with the text color.
    pub fn icon(mut self, svg: &'static [u8]) -> Self {
        self.icon = Some(svg);
        self
    }

    /// A smaller second line under the label, such as a plan name or an email address.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks the row for the current page.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn size(mut self, size: SidebarMenuButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    fn render(self, collapsed: bool, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let (accent, accent_fg, fg, muted_fg, primary, primary_fg) = (
            theme.accent,
            theme.accent_foreground,
            theme.foreground,
            theme.muted_foreground,
            theme.primary,
            theme.primary_foreground,
        );
        let lg = self.size == SidebarMenuButtonSize::Lg;
        let text = if self.active { accent_fg } else { fg };

        let icon = self.icon.map(|data| {
            let glyph = svg().data(data).flex_none().size(px(16.0));
            if lg {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(32.0))
                    .rounded(px(8.0))
                    .bg(primary)
                    .child(glyph.text_color(primary_fg))
                    .into_any_element()
            } else {
                glyph.text_color(text).into_any_element()
            }
        });

        let label = SharedString::clone(&self.label);
        let button = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .overflow_hidden()
            .rounded(px(6.0))
            .text_sm()
            .text_color(text)
            .cursor_pointer()
            .map(|this| match (collapsed, lg) {
                // The icon-only square; a large button's 32px tile already fills it.
                (true, true) => this.size(px(32.0)),
                (true, false) => this.size(px(32.0)).justify_center(),
                (false, true) => this.w_full().h(px(48.0)).p_2(),
                (false, false) => this.w_full().h(px(32.0)).p_2(),
            })
            .when(self.active, |this| this.bg(accent).font_weight(FontWeight::MEDIUM))
            .hover(move |style| style.bg(accent).text_color(accent_fg))
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .children(icon)
            .when(!collapsed, |this| {
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .when(lg, |this| this.font_weight(FontWeight::SEMIBOLD))
                                .child(self.label),
                        )
                        .when_some(self.description, |this, description| {
                            this.child(div().truncate().text_xs().text_color(muted_fg).child(description))
                        }),
                )
            });

        if collapsed {
            Tooltip::new(self.id, label).side(Side::Right).trigger(button).into_any_element()
        } else {
            button.into_any_element()
        }
    }
}

/// A labelled list of menu buttons.
pub struct SidebarGroup {
    label: Option<SharedString>,
    buttons: Vec<SidebarMenuButton>,
}

impl SidebarGroup {
    pub fn new() -> Self {
        Self { label: None, buttons: Vec::new() }
    }

    /// A small heading, hidden while the sidebar is collapsed.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn button(mut self, button: SidebarMenuButton) -> Self {
        self.buttons.push(button);
        self
    }
}

impl Default for SidebarGroup {
    fn default() -> Self {
        Self::new()
    }
}

/// shadcn's app sidebar: a header, scrolling groups of menu buttons, and a footer. The parent
/// view owns `collapsed` and which button is active; collapsing shrinks the sidebar to its icons.
/// The parts are typed rather than free-form children so the sidebar can hand `collapsed` down.
#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    collapsed: bool,
    header: Vec<SidebarMenuButton>,
    groups: Vec<SidebarGroup>,
    footer: Vec<SidebarMenuButton>,
}

impl Sidebar {
    pub fn new(id: impl Into<ElementId>, collapsed: bool) -> Self {
        Self {
            id: id.into(),
            collapsed,
            header: Vec::new(),
            groups: Vec::new(),
            footer: Vec::new(),
        }
    }

    /// A button pinned above the groups, usually the app or team switcher.
    pub fn header(mut self, button: SidebarMenuButton) -> Self {
        self.header.push(button);
        self
    }

    pub fn group(mut self, group: SidebarGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// A button pinned below the groups, usually the signed-in account.
    pub fn footer(mut self, button: SidebarMenuButton) -> Self {
        self.footer.push(button);
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let collapsed = self.collapsed;
        let child_id =
            |name: String| ElementId::NamedChild(Arc::new(self.id.clone()), name.into());
        let theme = cx.theme();
        // shadcn's `--sidebar` sits a step off the page background; half of `muted` lands there
        // in both themes without a dedicated token.
        let (bg, border, muted_fg) = (theme.muted.opacity(0.5), theme.border, theme.muted_foreground);

        let stack = |buttons: Vec<SidebarMenuButton>, cx: &App| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .children(buttons.into_iter().map(|button| button.render(collapsed, cx)))
        };
        let header = (!self.header.is_empty()).then(|| stack(self.header, cx));
        let footer = (!self.footer.is_empty()).then(|| stack(self.footer, cx));
        let groups: Vec<_> = self
            .groups
            .into_iter()
            .enumerate()
            .map(|(ix, group)| {
                div()
                    .flex()
                    .flex_col()
                    .p_2()
                    .when_some(group.label, |this, label| {
                        // Like shadcn's `transition-[margin,opacity]`, the label slides up under
                        // the group above and fades out, rather than disappearing at once.
                        this.child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .h(GROUP_LABEL_HEIGHT)
                                .px_2()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(muted_fg)
                                .whitespace_nowrap()
                                .child(label)
                                .with_spring(
                                    child_id(format!("group-label-{ix}")),
                                    SpringAnimation::new(COLLAPSE_SPRING).to(collapsed),
                                    |this, phase| {
                                        let phase = phase.interpolate_clamped(0.0, 1.0);
                                        this.mt(-GROUP_LABEL_HEIGHT * phase).opacity(1.0 - phase)
                                    },
                                ),
                        )
                    })
                    .child(stack(group.buttons, cx).p_0())
            })
            .collect();

        let width_id = child_id("width".into());
        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            // Clips the expanded layout while the width is still catching up to it.
            .overflow_hidden()
            .bg(bg)
            .border_r_1()
            .border_color(border)
            .children(header)
            .child(
                ScrollArea::new("sidebar-content")
                    .flex_1()
                    .min_h_0()
                    .child(div().flex().flex_col().children(groups)),
            )
            .children(footer)
            // A freshly mounted spring starts at its target, so the sidebar doesn't animate in.
            .with_spring(
                width_id,
                SpringAnimation::new(COLLAPSE_SPRING).to(collapsed),
                |this, phase| this.w(phase.interpolate_clamped(WIDTH, WIDTH_ICON)),
            )
    }
}

/// The button that collapses and expands the sidebar, usually placed in the page header.
#[derive(IntoElement)]
pub struct SidebarTrigger {
    id: ElementId,
    on_click: Option<ClickHandler>,
}

impl SidebarTrigger {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), on_click: None }
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SidebarTrigger {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (accent, fg) = (theme.accent, theme.foreground);
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(28.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .hover(move |style| style.bg(accent))
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .child(svg().data(PANEL_LEFT).size(px(16.0)).text_color(fg))
    }
}
