//! An iOS paywall: a full-screen cover that slides up with the app's icon, what the upgrade gives,
//! the plans as a grouped list, a Subscribe button and the links Apple's review guidelines ask for
//! (Restore Purchases, Terms, Privacy). It renders a [`PurchaseFlow`], so the prices and the saving
//! come from the store, and the App Store's purchase sheet takes over after Subscribe.

use std::rc::Rc;

use gpui::{
    anchored, deferred, div, point, prelude::*, px, AnyElement, App, ElementId, Entity, FontWeight, Hsla,
    SharedString, Window,
};

use crate::icons::{icon, CHECK, X};
use crate::ios::button::{Button, ButtonSize};
use crate::ios::kit::{clock, grouped_surface, is_dark, pressed, safe_area, system, text, Motion, SPRING};
use crate::theme::{mark_overlay, ActiveTheme, Theme};
use crate::ui::payments::{saving, Period, PurchaseFlow, Status};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// SF Symbols' `star.fill`, drawn as a path.
pub const STAR_FILL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d="M12 2.6l2.9 6.1 6.6.8-4.9 4.6 1.3 6.6L12 17.4l-5.9 3.3 1.3-6.6L2.5 9.5l6.6-.8z"/></svg>"#;

#[derive(IntoElement)]
pub struct Paywall {
    id: ElementId,
    open: bool,
    flow: Entity<PurchaseFlow>,
    icon: &'static [u8],
    tint: Option<Hsla>,
    title: SharedString,
    description: Option<SharedString>,
    benefits: Vec<SharedString>,
    terms_url: Option<SharedString>,
    privacy_url: Option<SharedString>,
    on_close: Option<Handler>,
}

impl Paywall {
    pub fn new(id: impl Into<ElementId>, open: bool, flow: Entity<PurchaseFlow>) -> Self {
        Self {
            id: id.into(),
            open,
            flow,
            icon: STAR_FILL,
            tint: None,
            title: "Upgrade".into(),
            description: None,
            benefits: Vec::new(),
            terms_url: None,
            privacy_url: None,
            on_close: None,
        }
    }

    /// The symbol on the app-icon tile above the title.
    pub fn icon(mut self, icon: &'static [u8]) -> Self {
        self.icon = icon;
        self
    }

    /// The tile's color. iOS indigo by default.
    pub fn tint(mut self, tint: impl Into<Hsla>) -> Self {
        self.tint = Some(tint.into());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// One line in the list of what the upgrade gives.
    pub fn benefit(mut self, benefit: impl Into<SharedString>) -> Self {
        self.benefits.push(benefit.into());
        self
    }

    /// Your terms of use. Apple requires a link to them on subscription paywalls.
    pub fn terms_url(mut self, url: impl Into<SharedString>) -> Self {
        self.terms_url = Some(url.into());
        self
    }

    /// Your privacy policy. Apple requires a link to it on subscription paywalls.
    pub fn privacy_url(mut self, url: impl Into<SharedString>) -> Self {
        self.privacy_url = Some(url.into());
        self
    }

    /// Called by the close button and by Done after a purchase.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

struct PaywallState {
    shown: Motion,
    was_open: bool,
}

impl RenderOnce for Paywall {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| PaywallState {
            shown: Motion::new(0.0),
            was_open: false,
        });
        let now = clock(cx);
        let open = self.open;
        let (shown, moving) = state.update(cx, |state, _| {
            if open != state.was_open {
                state.shown.animate_with(if open { 100.0 } else { 0.0 }, SPRING);
            }
            state.was_open = open;
            let moving = state.shown.tick(now);
            (state.shown.value().clamp(0.0, 110.0) / 100.0, moving)
        });
        if moving {
            window.request_animation_frame();
        }
        if !open && shown < 0.01 && !moving {
            return div().id(self.id);
        }
        mark_overlay(cx);

        let theme = cx.theme().clone();
        let viewport = window.viewport_size();
        let insets = safe_area(window, cx);
        let close = self.on_close.clone();
        let flow = self.flow.read(cx);
        let (owned, restored) = (flow.owned(), *flow.status() == Status::Restored);

        let body: AnyElement = if owned {
            subscribed(&self.title, restored, &theme, close.clone()).into_any_element()
        } else {
            offer(&self, &theme, window, cx).into_any_element()
        };

        let close_button = div()
            .id("paywall-close")
            .size(px(30.0))
            .rounded_full()
            .bg(theme.foreground.opacity(0.06))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .active(|s| s.opacity(0.6))
            .child(icon(X).size(px(14.0)).text_color(theme.muted_foreground))
            .on_click({
                let close = close.clone();
                move |_, window, cx| {
                    if let Some(close) = close.as_ref() {
                        close(window, cx);
                    }
                }
            });

        // A full-screen cover slides the whole page up from the bottom edge.
        let page = div()
            .id("paywall-page")
            .occlude()
            .w(viewport.width)
            .h(viewport.height)
            .mt(viewport.height * (1.0 - shown.min(1.0)))
            .bg(theme.background)
            .text_color(theme.foreground)
            .pt(insets.top)
            .pb(insets.bottom.max(px(20.0)))
            .flex()
            .flex_col()
            .child(div().flex_none().px(px(20.0)).pt(px(4.0)).flex().justify_end().child(close_button))
            .child(body);

        div().id(self.id).child(
            deferred(anchored().position(point(px(0.0), px(0.0))).child(
                div().id("paywall-layer").w(viewport.width).h(viewport.height).child(page).when(!open, |this| {
                    this.child(div().id("paywall-closing").absolute().inset_0().occlude())
                }),
            ))
            .with_priority(2),
        )
    }
}

/// The plan list's background: `secondarySystemGroupedBackground` on a white page.
fn group_fill(theme: &Theme) -> Hsla {
    if is_dark(theme) {
        grouped_surface(theme)
    } else {
        theme.muted
    }
}

fn offer(paywall: &Paywall, theme: &Theme, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let flow = paywall.flow.read(cx);
    let status = flow.status().clone();
    let busy = flow.busy();
    let products = flow.products().to_vec();
    let selected = flow.selected_index();
    let store = flow.store_name();
    let chosen = flow.selected().cloned();
    let blue = system::blue();

    let hero = div()
        .px(px(20.0))
        .pt(px(8.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .size(px(80.0))
                .rounded(px(18.0))
                .bg(paywall.tint.unwrap_or_else(system::indigo))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(paywall.icon).size(px(40.0)).text_color(gpui::white())),
        )
        .child(
            div()
                .text_size(px(text::LARGE_TITLE))
                .line_height(px(41.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_center()
                .child(paywall.title.clone()),
        )
        .when_some(paywall.description.clone(), |this, description| {
            this.child(
                div()
                    .max_w(px(330.0))
                    .text_size(px(text::BODY))
                    .line_height(px(22.0))
                    .text_center()
                    .text_color(theme.muted_foreground)
                    .child(description),
            )
        });

    let benefits = div().px(px(32.0)).pt(px(28.0)).flex().flex_col().gap(px(14.0)).children(
        paywall.benefits.iter().map(|benefit| {
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_none()
                        .size(px(22.0))
                        .rounded_full()
                        .bg(blue)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(CHECK).size(px(13.0)).text_color(gpui::white())),
                )
                .child(div().text_size(px(text::BODY)).line_height(px(22.0)).child(benefit.clone()))
        }),
    );

    let fill = group_fill(theme);
    let plans: AnyElement = match &status {
        Status::Loading => div().h(px(121.0)).rounded(px(12.0)).bg(fill).into_any_element(),
        Status::Unavailable(reason) => {
            let retry = paywall.flow.downgrade();
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(text::SUBHEADLINE))
                        .text_center()
                        .text_color(theme.muted_foreground)
                        .child(format!("Subscriptions aren't available. {reason}")),
                )
                .child(link("paywall-retry", "Try Again", px(text::BODY), move |_, cx| {
                    retry.update(cx, |flow, cx| flow.load(cx)).ok();
                }))
                .into_any_element()
        }
        _ => {
            let count = products.len();
            div()
                .rounded(px(12.0))
                .overflow_hidden()
                .bg(fill)
                .flex()
                .flex_col()
                .children(products.iter().enumerate().map(|(ix, product)| {
                    let pick = paywall.flow.downgrade();
                    div()
                        .id(("paywall-plan", ix))
                        .pl(px(16.0))
                        .cursor_pointer()
                        .active(|s| s.bg(pressed(theme)))
                        .on_click(move |_, _, cx| {
                            pick.update(cx, |flow, cx| flow.select(ix, cx)).ok();
                        })
                        .child(
                            div()
                                .min_h(px(60.0))
                                .pr(px(16.0))
                                .py(px(11.0))
                                .flex()
                                .items_center()
                                .gap(px(12.0))
                                .when(ix + 1 < count, |this| this.border_b(px(0.5)).border_color(theme.border))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .text_size(px(text::BODY))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(product.period.map_or("One Time", Period::adjective)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(text::SUBHEADLINE))
                                                .text_color(theme.muted_foreground)
                                                .child(product.price_per_period()),
                                        ),
                                )
                                .when_some(saving(product, &products), |this, percent| {
                                    this.child(
                                        div()
                                            .flex_none()
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(px(6.0))
                                            .bg(blue)
                                            .text_color(gpui::white())
                                            .text_size(px(text::CAPTION))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(format!("SAVE {percent}%")),
                                    )
                                })
                                .child(
                                    div().flex_none().size(px(22.0)).flex().items_center().justify_center().when(
                                        ix == selected,
                                        |this| this.child(icon(CHECK).size(px(20.0)).text_color(blue)),
                                    ),
                                ),
                        )
                }))
                .into_any_element()
        }
    };

    let label: SharedString = match &status {
        Status::Purchasing => "Connecting…".into(),
        Status::Restoring => "Restoring…".into(),
        _ if chosen.as_ref().is_some_and(|product| product.period.is_none()) => "Buy".into(),
        _ => "Subscribe".into(),
    };
    let buy = paywall.flow.downgrade();
    let restore = paywall.flow.downgrade();
    let note: Option<(SharedString, bool)> = match &status {
        Status::Pending => Some((
            "Waiting for approval. You'll get access as soon as the purchase is approved.".into(),
            false,
        )),
        Status::Failed(message) => Some((message.clone(), true)),
        Status::NothingToRestore => Some((format!("No purchases to restore on {store}.").into(), false)),
        _ => None,
    };
    // Only once there's a plan to describe; with none loaded there's nothing being charged.
    let fine_print = chosen.as_ref().map(|product| {
        if product.period.is_some() {
            "Charged to your Apple Account. Renews automatically unless canceled at least 24 hours before the end of the period."
        } else {
            "Charged once to your Apple Account."
        }
    });

    let mut links = div().flex().justify_center().gap(px(20.0)).child(link(
        "paywall-restore",
        "Restore Purchases",
        px(text::FOOTNOTE),
        move |_, cx| {
            restore.update(cx, |flow, cx| flow.restore(cx)).ok();
        },
    ));
    for (id, label, url) in [("paywall-terms", "Terms", &paywall.terms_url), ("paywall-privacy", "Privacy", &paywall.privacy_url)] {
        if let Some(url) = url.clone() {
            links = links.child(link(id, label, px(text::FOOTNOTE), move |_, cx| cx.open_url(&url)));
        }
    }

    let actions = div()
        .pt(px(20.0))
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            Button::new("paywall-subscribe", label)
                .size(ButtonSize::Large)
                .full_width(true)
                .disabled(busy || chosen.is_none())
                .on_click(move |_, _, cx| {
                    buy.update(cx, |flow, cx| flow.buy(cx)).ok();
                }),
        )
        .when_some(note, |this, (note, error)| {
            this.child(
                div()
                    .text_size(px(text::FOOTNOTE))
                    .text_center()
                    .text_color(if error { system::red() } else { theme.muted_foreground })
                    .child(note),
            )
        })
        .child(links)
        .children(fine_print.map(|fine_print| {
            div()
                .px(px(12.0))
                .text_size(px(text::CAPTION))
                .line_height(px(16.0))
                .text_center()
                .text_color(theme.muted_foreground)
                .child(fine_print)
        }));

    div()
        .id("paywall-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(hero)
        .child(benefits)
        .child(div().flex_1().min_h(px(24.0)))
        .child(div().px(px(20.0)).child(plans).child(actions))
}

/// Tinted text that dims while pressed, like a borderless SwiftUI button.
fn link(
    id: &'static str,
    label: &'static str,
    size: gpui::Pixels,
    handler: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .py(px(4.0))
        .text_size(size)
        .text_color(system::blue())
        .cursor_pointer()
        .active(|s| s.opacity(0.4))
        .on_click(move |_, window, cx| handler(window, cx))
        .child(label)
}

/// After a purchase or restore.
fn subscribed(title: &SharedString, restored: bool, theme: &Theme, close: Option<Handler>) -> impl IntoElement {
    div()
        .flex_1()
        .px(px(20.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .child(div().flex_1())
        .child(
            div()
                .size(px(80.0))
                .rounded_full()
                .bg(system::green())
                .flex()
                .items_center()
                .justify_center()
                .child(icon(CHECK).size(px(40.0)).text_color(gpui::white())),
        )
        .child(
            div()
                .text_size(px(text::LARGE_TITLE))
                .line_height(px(41.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_center()
                .child(format!("You're on {title}")),
        )
        .child(
            div()
                .max_w(px(330.0))
                .text_size(px(text::BODY))
                .line_height(px(22.0))
                .text_center()
                .text_color(theme.muted_foreground)
                .child(if restored {
                    "Your purchase is restored on this iPhone."
                } else {
                    "You're all set. Manage your subscription anytime in Settings."
                }),
        )
        .child(div().flex_1())
        .child(Button::new("paywall-done", "Done").size(ButtonSize::Large).full_width(true).on_click(
            move |_, window, cx| {
                if let Some(close) = close.as_ref() {
                    close(window, cx);
                }
            },
        ))
}
