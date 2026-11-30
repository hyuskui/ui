//! sidebar-09
//!
//! Collapsible nested sidebars
//! @order 9

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::scroll_area::ScrollArea;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarGroup, SidebarMenuButton, SidebarMenuButtonSize, SidebarTrigger};
use crate::ui::switch::Switch;

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const COMMAND: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"/></svg>"#;
const INBOX: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/></svg>"#;
const FILE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#;
const SEND: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z"/><path d="m21.854 2.147-10.94 10.939"/></svg>"#;
const JUNK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="m9.5 17 5-5"/><path d="m9.5 12 5 5"/></svg>"#;
const TRASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;
const SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#;

const FOLDERS: [(&str, &[u8]); 5] = [("Inbox", INBOX), ("Drafts", FILE), ("Sent", SEND), ("Junk", JUNK), ("Trash", TRASH)];

/// Sender, subject, when, preview, and whether it's unread.
const MAILS: [(&str, &str, &str, &str, bool); 8] = [
    ("Ada Lovelace", "Meeting Tomorrow", "09:34 AM", "A reminder about our meeting tomorrow at 10 AM. Please come with your notes on the engine.", true),
    ("Charles Babbage", "Re: Project Update", "Yesterday", "Thanks for the update. The progress looks great so far. Let's schedule a call to go over next steps.", true),
    ("Grace Hopper", "Weekend Plans", "2 days ago", "Hey everyone! I'm thinking of organizing a team outing this weekend. Would you be interested?", false),
    ("Alan Turing", "Re: Question about Budget", "2 days ago", "I've reviewed the budget numbers you sent over. Can we set up a quick call to discuss a few items?", false),
    ("Katherine Johnson", "Important Announcement", "1 week ago", "Please join us for an all-hands meeting this Friday at 3 PM. We have exciting news to share.", true),
    ("Margaret Hamilton", "Feedback on Proposal", "1 week ago", "Thank you for sending over the proposal. I've reviewed it and have some thoughts to share.", false),
    ("Dennis Ritchie", "New Project Idea", "1 week ago", "I've been brainstorming and came up with an interesting project concept. Do you have time this week?", false),
    ("Barbara Liskov", "Updated Schedule", "1 week ago", "I wanted to let you know that there have been some changes to the project schedule.", false),
];

#[derive(Default)]
pub struct Sidebar09 {
    /// Hides the mail list, leaving only the rail of folders.
    collapsed: bool,
    folder: usize,
    unread_only: bool,
}

impl Render for Sidebar09 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The first sidebar: a rail of folders that never expands; labels live in tooltips.
        let folders = FOLDERS.iter().enumerate().fold(SidebarGroup::new(), |group, (ix, (name, icon))| {
            group.button(SidebarMenuButton::new(("folder", ix), *name).icon(icon).active(ix == self.folder).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.folder = ix;
                    this.collapsed = false;
                    cx.notify();
                }),
            ))
        });
        let rail = Sidebar::new("rail", true)
            .header(SidebarMenuButton::new("company", "Acme Inc").icon(COMMAND).size(SidebarMenuButtonSize::Lg))
            .group(folders)
            .footer_child(div().flex().justify_center().child(Avatar::new("AL").size(AvatarSize::Custom(px(32.0)))));

        let unread_toggle = Switch::new("unreads", self.unread_only).on_toggle(cx.listener(|this, on: &bool, _, cx| {
            this.unread_only = *on;
            cx.notify();
        }));
        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));

        let theme = cx.theme().clone();
        let accent = theme.accent;
        let search_input = window.use_keyed_state("search", cx, |_, cx| TextInput::new(cx).placeholder("Type to search...").bare());

        // The second sidebar: the folder's mail.
        let mails = MAILS.iter().filter(|mail| !self.unread_only || mail.4).map(|(from, subject, when, preview, unread)| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .p_4()
                .border_b_1()
                .border_color(theme.border)
                .text_sm()
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().font_weight(FontWeight::MEDIUM).child(*from))
                        .when(*unread, |this| this.child(div().size(px(6.0)).rounded_full().bg(theme.ring)))
                        .child(div().ml_auto().text_xs().text_color(theme.muted_foreground).child(*when)),
                )
                .child(div().font_weight(FontWeight::MEDIUM).child(*subject))
                .child(div().text_xs().text_color(theme.muted_foreground).line_clamp(2).child(*preview))
        });
        let list = (!self.collapsed).then(|| {
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(320.0))
                .h_full()
                .border_r_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.5))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .border_b_1()
                        .border_color(theme.border)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(div().text_base().font_weight(FontWeight::MEDIUM).child(FOLDERS[self.folder].0))
                                .child(div().flex().items_center().gap_2().text_sm().child("Unreads").child(unread_toggle)),
                        )
                        .child(InputGroup::new(search_input).leading(svg().data(SEARCH).size(px(16.0)).text_color(theme.muted_foreground))),
                )
                .child(ScrollArea::new("mails").flex_1().min_h_0().child(div().flex().flex_col().children(mails)))
        });

        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(rail)
            .children(list)
            .child(page(trigger, &["All Inboxes", FOLDERS[self.folder].0], cx))
    }
}

/// The page beside the sidebar: a header with the sidebar toggle and a breadcrumb, over
/// placeholder content.
fn page(trigger: impl IntoElement, trail: &[&str], cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border) = (theme.muted, theme.border);
    let tile = move || div().rounded(px(12.0)).bg(muted.opacity(0.5));
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .h(px(64.0))
                .px_4()
                .border_b_1()
                .border_color(border)
                .child(trigger)
                .child(div().h(px(16.0)).mr_2().child(Separator::vertical()))
                .child(trail.iter().fold(Breadcrumb::new("trail"), |crumbs, item| crumbs.item(item.to_string()))),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(div().flex().gap_4().children((0..3).map(move |_| tile().flex_1().h(px(180.0)))))
                .child(tile().flex_1()),
        )
}
