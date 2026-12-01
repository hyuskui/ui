//! sidebar-09
//!
//! Collapsible nested sidebars
//! @order 9

use gpui::{div, prelude::*, px, App, Context, Div, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::input::TextInput;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarGroup, SidebarMenuButton, SidebarMenuButtonSize, SidebarTrigger};
use crate::ui::switch::Switch;
use crate::icons::{ARCHIVE_X, COMMAND, FILE, INBOX, SEND, TRASH_2};

const FOLDERS: [(&str, &[u8]); 5] = [("Inbox", INBOX), ("Drafts", FILE), ("Sent", SEND), ("Junk", ARCHIVE_X), ("Trash", TRASH_2)];

/// Sender, subject, when, preview, and whether it's unread.
const MAILS: [(&str, &str, &str, &str, bool); 10] = [
    ("William Smith", "Meeting Tomorrow", "09:34 AM", "Hi team, just a reminder about our meeting tomorrow at 10 AM. Please come prepared with your project updates.", true),
    ("Alice Smith", "Re: Project Update", "Yesterday", "Thanks for the update. The progress looks great so far. Let's schedule a call to discuss the next steps.", true),
    ("Bob Johnson", "Weekend Plans", "2 days ago", "Hey everyone! I'm thinking of organizing a team outing this weekend. Would you be interested in a hiking trip or a beach day?", true),
    ("Emily Davis", "Re: Question about Budget", "2 days ago", "I've reviewed the budget numbers you sent over. Can we set up a quick call to discuss some potential adjustments?", true),
    ("Michael Wilson", "Important Announcement", "1 week ago", "Please join us for an all-hands meeting this Friday at 3 PM. We have some exciting news to share about the company's future.", true),
    ("Sarah Brown", "Re: Feedback on Proposal", "1 week ago", "Thank you for sending over the proposal. I've reviewed it and have some thoughts. Could we schedule a meeting to discuss my feedback in detail?", true),
    ("David Lee", "New Project Idea", "1 week ago", "I've been brainstorming and came up with an interesting project concept. Do you have time this week to discuss its potential impact and feasibility?", true),
    ("Olivia Wilson", "Vacation Plans", "1 week ago", "Just a heads up that I'll be taking a two-week vacation next month. I'll make sure all my projects are up to date before I leave.", true),
    ("James Martin", "Re: Conference Registration", "1 week ago", "I've completed the registration for the upcoming tech conference. Let me know if you need any additional information from my end.", true),
    ("Sophia White", "Team Dinner", "1 week ago", "To celebrate our recent project success, I'd like to organize a team dinner. Are you available next Friday evening? Please let me know your preferences.", true),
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
        let rail = Sidebar::new("rail", true).style(SidebarStyle::NewYork)
            .header(SidebarMenuButton::new("company", "Acme Inc").icon(COMMAND).size(SidebarMenuButtonSize::Lg))
            .group(folders)
            .footer_child(div().flex().justify_center().child(Avatar::new("CN").src("https://avatars.githubusercontent.com/u/124599?v=4").size(AvatarSize::Custom(px(32.0))).radius(cx.theme().radius_lg())));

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
        // Each mail: sender and date, the subject, then two lines of its opening
        // (`text-sm leading-tight`, 8px apart).
        let mails = MAILS.iter().filter(|mail| !self.unread_only || mail.4).map(|(from, subject, when, preview, _)| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .border_b_1()
                .border_color(theme.border)
                .text_sm()
                .line_height(px(17.5))
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().child(*from))
                        .child(div().ml_auto().text_xs().child(*when)),
                )
                .child(div().font_weight(FontWeight::MEDIUM).child(*subject))
                .child(div().w(px(260.0)).text_xs().line_height(px(15.0)).line_clamp(2).child(*preview))
        });
        let list = (!self.collapsed).then(|| {
            div()
                .flex()
                .flex_col()
                .flex_none()
                // shadcn's block sets `--sidebar-width: 350px`, shared with the 49px icon rail.
                .w(px(301.0))
                .h_full()
                .border_r_1()
                .border_color(theme.border)
                .bg(theme.background.blend(theme.muted.opacity(0.5)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(14.0))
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
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .h(px(32.0))
                                .px_3()
                                .rounded(theme.radius - px(2.0))
                                .border_1()
                                .border_color(theme.input)
                                .bg(theme.background)
                                .text_sm()
                                .child(div().flex_1().child(search_input)),
                        ),
                )
                .child(div().id("mails").flex_1().min_h_0().overflow_y_scroll().child(div().flex().flex_col().children(mails)))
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

/// The page beside the sidebar: a bordered header with the sidebar toggle and a breadcrumb,
/// over a column of placeholder rows.
fn page(trigger: impl IntoElement, trail: &[&str], cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border, radius) = (theme.muted, theme.border, theme.radius);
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
                .p_4()
                .border_b_1()
                .border_color(border)
                .child(div().ml(px(-4.0)).child(trigger))
                .child(div().h(px(16.0)).mr_2().child(Separator::vertical()))
                .child(trail.iter().fold(Breadcrumb::new("trail"), |crumbs, item| crumbs.item(item.to_string()))),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .children((0..24).map(move |_| div().flex_none().h(px(48.0)).w_full().rounded(radius).bg(muted.opacity(0.5)))),
        )
}
