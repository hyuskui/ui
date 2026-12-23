//! Checkout: a card that sells a plan through Stripe Checkout on desktop and the web. Pick a plan
//! and see the total, then "Continue to checkout" opens Stripe's payment page. While it's open the
//! card waits ("Finish paying in your browser", with Reopen and Cancel), then shows the result once
//! your server confirms the payment. It renders a [`PurchaseFlow`], usually over `StripeCheckout`.

use std::rc::Rc;

use gpui::{div, prelude::*, px, AnyElement, App, ElementId, Entity, FontWeight, SharedString, Window};

use crate::icons::{icon, CHECK, LOCK};
use crate::theme::{ActiveTheme, Theme};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::payments::{saving, Period, PurchaseFlow, Status};
use crate::ui::spinner::Spinner;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Checkout {
    id: ElementId,
    flow: Entity<PurchaseFlow>,
    title: SharedString,
    description: Option<SharedString>,
    tax_note: SharedString,
    on_done: Option<Handler>,
}

impl Checkout {
    pub fn new(id: impl Into<ElementId>, flow: Entity<PurchaseFlow>) -> Self {
        Self {
            id: id.into(),
            flow,
            title: "Upgrade".into(),
            description: None,
            tax_note: "Calculated by Stripe".into(),
            on_done: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What the Tax line says. Stripe Tax works it out on the payment page by default.
    pub fn tax_note(mut self, note: impl Into<SharedString>) -> Self {
        self.tax_note = note.into();
        self
    }

    /// Called by Done once the payment has gone through.
    pub fn on_done(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_done = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let status = self.flow.read(cx).status().clone();
        let body: AnyElement = match status {
            Status::Waiting => waiting(&self, &theme).into_any_element(),
            Status::Purchased | Status::Restored => {
                let name = self.flow.read(cx).selected().map(|product| product.title.clone());
                paid(&self, name, &theme).into_any_element()
            }
            _ => choose(&self, &theme, cx).into_any_element(),
        };
        div()
            .id(self.id.clone())
            .w_full()
            .max_w(px(360.0))
            .p(px(24.0))
            .rounded(theme.radius_xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(body)
    }
}

fn heading(title: impl Into<SharedString>, description: Option<SharedString>, theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(title.into()))
        .when_some(description, |this, description| {
            this.child(div().text_sm().text_color(theme.muted_foreground).child(description))
        })
}

/// The plans, the order summary and "Continue to checkout".
fn choose(checkout: &Checkout, theme: &Theme, cx: &mut App) -> impl IntoElement {
    let flow = checkout.flow.read(cx);
    let status = flow.status().clone();
    let products = flow.products().to_vec();
    let selected = flow.selected_index();
    let chosen = flow.selected().cloned();
    let busy = flow.busy();

    let plans: AnyElement = match &status {
        Status::Loading => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children((0..2).map(|_| div().h(px(62.0)).rounded(theme.radius_md()).bg(theme.muted)))
            .into_any_element(),
        Status::Unavailable(reason) => {
            let retry = checkout.flow.downgrade();
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(12.0))
                .child(div().text_sm().text_color(theme.muted_foreground).child(format!("Checkout isn't available. {reason}")))
                .child(Button::new("checkout-retry", "Try again").variant(ButtonVariant::Outline).on_click(
                    move |_, _, cx| {
                        retry.update(cx, |flow, cx| flow.load(cx)).ok();
                    },
                ))
                .into_any_element()
        }
        _ => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(products.iter().enumerate().map(|(ix, product)| {
                let pick = checkout.flow.downgrade();
                let on = ix == selected;
                div()
                    .id(("checkout-plan", ix))
                    .px(px(16.0))
                    .py(px(12.0))
                    .rounded(theme.radius_md())
                    .border_1()
                    .border_color(if on { theme.primary } else { theme.border })
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.muted.opacity(0.5)))
                    .on_click(move |_, _, cx| {
                        pick.update(cx, |flow, cx| flow.select(ix, cx)).ok();
                    })
                    .child(
                        div()
                            .flex_none()
                            .size(px(16.0))
                            .rounded_full()
                            .border_1()
                            .border_color(theme.primary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(on, |this| this.child(div().size(px(8.0)).rounded_full().bg(theme.primary))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(product.period.map_or("One time", Period::adjective)),
                            )
                            .child(div().text_xs().text_color(theme.muted_foreground).child(product.price_per_period())),
                    )
                    .when_some(saving(product, &products), |this, percent| {
                        this.child(Badge::new(format!("Save {percent}%")).variant(BadgeVariant::Secondary))
                    })
            }))
            .into_any_element(),
    };

    let summary = chosen.as_ref().map(|product| {
        let item = match product.period {
            Some(period) => format!("{}, {}", product.title, period.adjective().to_lowercase()),
            None => product.title.to_string(),
        };
        let line = |label: SharedString, value: SharedString, strong: bool| {
            div()
                .flex()
                .justify_between()
                .gap(px(12.0))
                .text_sm()
                .text_color(if strong { theme.card_foreground } else { theme.muted_foreground })
                .child(div().when(strong, |this| this.font_weight(FontWeight::MEDIUM)).child(label))
                .child(div().when(strong, |this| this.font_weight(FontWeight::SEMIBOLD)).child(value))
        };
        div()
            .pt(px(16.0))
            .border_t_1()
            .border_color(theme.border)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(line(item.into(), product.price.clone(), false))
            .child(line("Tax".into(), checkout.tax_note.clone(), false))
            .child(line("Due today".into(), product.price.clone(), true))
    });

    let note: Option<(SharedString, bool)> = match &status {
        Status::Failed(message) => Some((message.clone(), true)),
        Status::Pending => Some(("Your payment is processing. Pro turns on when it clears.".into(), false)),
        Status::NothingToRestore => Some(("No earlier purchase found.".into(), false)),
        _ => None,
    };
    let buy = checkout.flow.downgrade();

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(heading(checkout.title.clone(), checkout.description.clone(), theme))
        .child(plans)
        .children(summary)
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(
                    Button::new("checkout-continue", "Continue to checkout")
                        .size(ButtonSize::Lg)
                        .full_width()
                        // A payment still settling is money on the way; don't take it twice.
                        .disabled(busy || chosen.is_none() || status == Status::Pending)
                        .on_click(move |_, _, cx| {
                            buy.update(cx, |flow, cx| flow.buy(cx)).ok();
                        }),
                )
                .when_some(note, |this, (note, error)| {
                    this.child(
                        div()
                            .text_sm()
                            .text_center()
                            .text_color(if error { theme.destructive } else { theme.muted_foreground })
                            .child(note),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(icon(LOCK).size(px(14.0)).text_color(theme.muted_foreground))
                        .child("Secure payment on Stripe's page"),
                ),
        )
}

/// Stripe's page is open in the browser.
fn waiting(checkout: &Checkout, theme: &Theme) -> impl IntoElement {
    let reopen = checkout.flow.downgrade();
    let cancel = checkout.flow.downgrade();
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(Spinner::new().size(px(28.0)).color(theme.card_foreground))
        .child(heading(
            "Finish paying in your browser",
            Some("Stripe Checkout is open in your browser. This window updates as soon as the payment goes through.".into()),
            theme,
        ))
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .child(Button::new("checkout-reopen", "Reopen checkout").variant(ButtonVariant::Outline).on_click(
                    move |_, _, cx| {
                        reopen.update(cx, |flow, cx| flow.reopen(cx)).ok();
                    },
                ))
                .child(Button::new("checkout-cancel", "Cancel").variant(ButtonVariant::Ghost).on_click(
                    move |_, _, cx| {
                        cancel.update(cx, |flow, cx| flow.cancel(cx)).ok();
                    },
                )),
        )
}

/// The payment went through.
fn paid(checkout: &Checkout, name: Option<SharedString>, theme: &Theme) -> impl IntoElement {
    let done = checkout.on_done.clone();
    let manage = checkout.flow.downgrade();
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .size(px(40.0))
                .rounded_full()
                .bg(theme.primary)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(CHECK).size(px(20.0)).text_color(theme.primary_foreground)),
        )
        .child(heading(
            match name {
                Some(name) => format!("You're on {name}"),
                None => "Payment received".into(),
            },
            Some("Payment received. Stripe emailed your receipt, and it's on for every device you sign in on.".into()),
            theme,
        ))
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .child(Button::new("checkout-done", "Done").on_click(move |_, window, cx| {
                    if let Some(done) = done.as_ref() {
                        done(window, cx);
                    }
                }))
                .child(Button::new("checkout-manage", "Manage billing").variant(ButtonVariant::Ghost).on_click(
                    move |_, _, cx| {
                        manage.update(cx, |flow, cx| flow.manage(cx)).ok();
                    },
                )),
        )
}
