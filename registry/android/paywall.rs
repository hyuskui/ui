//! A Material 3 paywall: a full-screen page that rises over the app with what the upgrade gives,
//! a card per plan, Subscribe and Restore purchases. It renders a [`PurchaseFlow`], so the prices,
//! the saving and the button label come from the store, and Google Play's purchase sheet takes
//! over after Subscribe. Back closes it.

use std::rc::Rc;

use gpui::{
    anchored, deferred, div, point, prelude::*, px, AnyElement, App, ElementId, Entity, FontWeight, SharedString,
    Window,
};

use crate::android::kit::{
    clock, colors, modal_focus, on_back, safe_area, symbols, text, text_button, Colors, Motion, TypeScale, SPRING,
};
use crate::android::top_app_bar::icon_button;
use crate::icons::icon;
use crate::theme::mark_overlay;
use crate::ui::payments::{saving, Period, PurchaseFlow, Status};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Paywall {
    id: ElementId,
    open: bool,
    flow: Entity<PurchaseFlow>,
    icon: &'static [u8],
    title: SharedString,
    description: Option<SharedString>,
    benefits: Vec<SharedString>,
    on_close: Option<Handler>,
}

impl Paywall {
    pub fn new(id: impl Into<ElementId>, open: bool, flow: Entity<PurchaseFlow>) -> Self {
        Self {
            id: id.into(),
            open,
            flow,
            icon: symbols::STAR_FILLED,
            title: "Upgrade".into(),
            description: None,
            benefits: Vec::new(),
            on_close: None,
        }
    }

    /// The symbol in the tile above the title.
    pub fn icon(mut self, icon: &'static [u8]) -> Self {
        self.icon = icon;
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

    /// One line in the checked list of what the upgrade gives.
    pub fn benefit(mut self, benefit: impl Into<SharedString>) -> Self {
        self.benefits.push(benefit.into());
        self
    }

    /// Called by the close button, Back, and Done after a purchase.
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
            (state.shown.value().clamp(0.0, 100.0) / 100.0, moving)
        });
        if moving {
            window.request_animation_frame();
        }
        if !open && shown < 0.01 && !moving {
            return div().id(self.id);
        }
        mark_overlay(cx);

        let c = colors(cx);
        let viewport = window.viewport_size();
        let insets = safe_area(window, cx);
        let close = self.on_close.clone();
        let flow = self.flow.read(cx);
        let status = flow.status().clone();

        let body: AnyElement = if flow.owned() {
            subscribed(&self.title, &status, &c, close.clone()).into_any_element()
        } else {
            offer(&self, &c, cx).into_any_element()
        };

        let page = div()
            .id("paywall-page")
            .occlude()
            .w(viewport.width)
            .h(viewport.height)
            // Rises from just below as it fades in, like a full-screen dialog.
            .mt(px((1.0 - shown) * 56.0))
            .opacity(shown)
            .bg(c.surface)
            .text_color(c.on_surface)
            .font_family(text::FONT)
            .pt(insets.top)
            .pb(insets.bottom)
            .flex()
            .flex_col()
            .child(
                div().flex_none().h(px(56.0)).px(px(4.0)).flex().items_center().child(icon_button(
                    "paywall-close",
                    symbols::CLOSE,
                    c.on_surface_variant,
                    {
                        let close = close.clone();
                        move |window, cx| {
                            if let Some(close) = close.as_ref() {
                                close(window, cx);
                            }
                        }
                    },
                )),
            )
            .child(body);

        let focus = modal_focus((self.id.clone(), "focus"), open, window, cx);
        let layer = div()
            .id("paywall-layer")
            .track_focus(&focus)
            .w(viewport.width)
            .h(viewport.height)
            .child(page)
            .when(!open, |this| this.child(div().id("paywall-closing").absolute().inset_0().occlude()));
        let layer = on_back(layer, close.filter(|_| open));
        div().id(self.id).child(deferred(anchored().position(point(px(0.0), px(0.0))).child(layer)).with_priority(2))
    }
}

/// The hero, benefits, plans and actions.
fn offer(paywall: &Paywall, c: &Colors, cx: &mut App) -> impl IntoElement {
    let flow = paywall.flow.read(cx);
    let status = flow.status().clone();
    let busy = flow.busy();
    let products = flow.products().to_vec();
    let selected = flow.selected_index();
    let store = flow.store_name();
    let chosen = flow.selected().cloned();

    let hero = div()
        .px(px(24.0))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .size(px(64.0))
                .rounded(px(16.0))
                .bg(c.primary_container)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(paywall.icon).size(px(32.0)).text_color(c.on_primary_container)),
        )
        .child(div().type_scale(text::HEADLINE_MEDIUM).child(paywall.title.clone()))
        .when_some(paywall.description.clone(), |this, description| {
            this.child(div().type_scale(text::BODY_LARGE).text_color(c.on_surface_variant).child(description))
        });

    let benefits = div().px(px(24.0)).pt(px(24.0)).flex().flex_col().gap(px(12.0)).children(
        paywall.benefits.iter().map(|benefit| {
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(icon(symbols::CHECK).size(px(24.0)).text_color(c.on_surface))
                .child(div().type_scale(text::BODY_LARGE).child(benefit.clone()))
        }),
    );

    let plans: AnyElement = match &status {
        Status::Loading => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children((0..2).map(|_| div().h(px(72.0)).rounded(px(16.0)).bg(c.surface_container)))
            .into_any_element(),
        Status::Unavailable(reason) => {
            let retry = paywall.flow.downgrade();
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .type_scale(text::BODY_MEDIUM)
                        .text_color(c.on_surface_variant)
                        .text_center()
                        .child(format!("Subscriptions aren't available. {reason}")),
                )
                .child(text_button("paywall-retry", "Try again", c.primary, move |_, cx| {
                    retry.update(cx, |flow, cx| flow.load(cx)).ok();
                }))
                .into_any_element()
        }
        _ => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(products.iter().enumerate().map(|(ix, product)| {
                let pick = paywall.flow.downgrade();
                let on = ix == selected;
                let mut price = product.price_per_period().to_string();
                if let Some(monthly) = product.monthly_price() {
                    price = format!("{price}, {monthly}");
                }
                div()
                    .id(("paywall-plan", ix))
                    .min_h(px(72.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .rounded(px(16.0))
                    .border(px(if on { 2.0 } else { 1.0 }))
                    .border_color(if on { c.primary } else { c.outline_variant })
                    .when(on, |this| this.bg(c.surface_container_low))
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(Colors::layered(c.surface, c.on_surface, 0.08)))
                    .on_click(move |_, _, cx| {
                        pick.update(cx, |flow, cx| flow.select(ix, cx)).ok();
                    })
                    .child(radio(on, c))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .type_scale(text::TITLE_MEDIUM)
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(product.period.map_or("One time", Period::adjective)),
                            )
                            .child(div().type_scale(text::BODY_MEDIUM).text_color(c.on_surface_variant).child(price)),
                    )
                    .when_some(saving(product, &products), |this, percent| {
                        this.child(
                            div()
                                .flex_none()
                                .type_scale(text::LABEL_MEDIUM)
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("Save {percent}%")),
                        )
                    })
            }))
            .into_any_element(),
    };

    let label: SharedString = match (&status, &chosen) {
        (Status::Purchasing, _) => format!("Opening {store}…").into(),
        (Status::Restoring, _) => "Checking your purchases…".into(),
        (_, Some(product)) => match product.period {
            Some(period) => format!("Subscribe for {}/{}", product.price, period.noun()).into(),
            None => format!("Buy for {}", product.price).into(),
        },
        _ => "Subscribe".into(),
    };
    let can_buy = chosen.is_some() && !busy;
    let buy = paywall.flow.downgrade();
    let restore = paywall.flow.downgrade();
    let note: Option<(SharedString, bool)> = match &status {
        Status::Pending => Some((
            format!("Your purchase is pending. You'll get {} as soon as {store} confirms it.", paywall.title).into(),
            false,
        )),
        Status::Failed(message) => Some((message.clone(), true)),
        Status::NothingToRestore => Some((format!("No earlier purchase found on {store}.").into(), false)),
        _ => None,
    };
    // Only once there's a plan to describe; with none loaded there's nothing being billed.
    let fine_print: Option<SharedString> = chosen.as_ref().map(|product| match product.period {
        Some(period) => format!(
            "Billed through {store}. Renews every {} until you cancel in Play Store subscriptions.",
            period.noun()
        )
        .into(),
        None => format!("Billed once through {store}.").into(),
    });

    let actions = div()
        .pt(px(16.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .id("paywall-subscribe")
                .h(px(56.0))
                .px(px(24.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .type_scale(text::TITLE_MEDIUM)
                .font_weight(FontWeight::MEDIUM)
                .bg(if can_buy { c.primary } else { c.on_surface.opacity(0.10) })
                .text_color(if can_buy { c.on_primary } else { c.on_surface.opacity(0.38) })
                .when(can_buy, |this| {
                    this.cursor_pointer()
                        .hover(|s| s.bg(Colors::layered(c.primary, c.on_primary, 0.08)))
                        .active(|s| s.bg(Colors::layered(c.primary, c.on_primary, 0.10)))
                        .on_click(move |_, _, cx| {
                            buy.update(cx, |flow, cx| flow.buy(cx)).ok();
                        })
                })
                .child(label),
        )
        .when_some(note, |this, (note, error)| {
            this.child(
                div()
                    .pt(px(4.0))
                    .type_scale(text::BODY_MEDIUM)
                    .text_center()
                    .text_color(if error { c.error } else { c.on_surface_variant })
                    .child(note),
            )
        })
        .child(text_button("paywall-restore", "Restore purchases", c.on_surface, move |_, cx| {
            restore.update(cx, |flow, cx| flow.restore(cx)).ok();
        }))
        .children(fine_print.map(|fine_print| {
            div()
                .pt(px(4.0))
                .px(px(8.0))
                .type_scale(text::BODY_SMALL)
                .text_center()
                .text_color(c.on_surface_variant)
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
        .child(div().px(px(16.0)).pb(px(16.0)).child(plans).child(actions))
}

/// A Material radio button: a 20dp ring, filled with a 10dp dot when selected.
fn radio(on: bool, c: &Colors) -> impl IntoElement {
    let color = if on { c.primary } else { c.on_surface_variant };
    div()
        .flex_none()
        .size(px(20.0))
        .rounded_full()
        .border(px(2.0))
        .border_color(color)
        .flex()
        .items_center()
        .justify_center()
        .when(on, |this| this.child(div().size(px(10.0)).rounded_full().bg(color)))
}

/// After a purchase or restore: the upgrade is on.
fn subscribed(title: &SharedString, status: &Status, c: &Colors, close: Option<Handler>) -> impl IntoElement {
    let line = if *status == Status::Restored {
        "Your purchase is restored on this device."
    } else {
        "Thanks for subscribing. Everything is unlocked on this device."
    };
    div()
        .flex_1()
        .px(px(24.0))
        .pb(px(24.0))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(16.0))
        .child(
            div()
                .size(px(64.0))
                .rounded_full()
                .bg(c.primary_container)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(symbols::CHECK).size(px(32.0)).text_color(c.on_primary_container)),
        )
        .child(div().type_scale(text::HEADLINE_MEDIUM).child(format!("You're on {title}")))
        .child(div().type_scale(text::BODY_LARGE).text_color(c.on_surface_variant).child(line))
        .child(div().flex_1())
        .child(
            div().flex().justify_center().child(
                div()
                    .id("paywall-done")
                    .h(px(56.0))
                    .px(px(32.0))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_scale(text::TITLE_MEDIUM)
                    .font_weight(FontWeight::MEDIUM)
                    .bg(c.primary)
                    .text_color(c.on_primary)
                    .cursor_pointer()
                    .hover(|s| s.bg(Colors::layered(c.primary, c.on_primary, 0.08)))
                    .on_click(move |_, window, cx| {
                        if let Some(close) = close.as_ref() {
                            close(window, cx);
                        }
                    })
                    .child("Done"),
            ),
        )
}
