//! Dashboard
//!
//! The /create page's preview: cards built from hyuskui components, drawn with the chosen theme.

use gpui::{div, hsla, prelude::*, px, AnyElement, Context, Div, FontWeight, SharedString, Window};

use crate::icons::{icon, AUDIO_LINES, CREDIT_CARD, LANDMARK, PLUS, TRENDING_UP, WALLET, X};
use crate::theme::{ActiveTheme, Theme};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::chart::{Chart, ChartKind, ChartSeries};
use crate::ui::empty::Empty;
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::item::{Item, ItemSize};
use crate::ui::progress::Progress;
use crate::ui::select::{Select, SelectOption};
use crate::ui::separator::Separator;
use crate::ui::slider::Slider;
use crate::ui::switch::Switch;
use crate::ui::textarea::Textarea;
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

/// Every card is this wide; the content inside is narrower by the 24px inset and 1px border on
/// each side. Selects take a fixed width, so they use the content width.
const CARD_WIDTH: f32 = 340.0;
const CONTENT_WIDTH: f32 = CARD_WIDTH - 2.0 * (24.0 + 1.0);
const PAYOUT_MAX: f32 = 5_000.0;
const FREQUENCIES: [&str; 3] = ["Daily", "Weekly", "Monthly"];

/// The preview's state. Text fields live in keyed window state; everything else is here.
pub struct DashboardPreview {
    currency: Option<SharedString>,
    currency_open: bool,
    payout: f32,
    threshold_saved: bool,
    email_notifications: bool,
    round_ups: bool,
    frequency: usize,
    order_type: Option<SharedString>,
    order_open: bool,
    orders_placed: usize,
}

// Starts with a currency, a $1,250 threshold and a market order, so `Default` is written out
// instead of derived.
impl Default for DashboardPreview {
    fn default() -> Self {
        Self {
            currency: Some("usd".into()),
            currency_open: false,
            payout: 1_250.0,
            threshold_saved: false,
            email_notifications: true,
            round_ups: false,
            frequency: 1,
            order_type: Some("market".into()),
            order_open: false,
            orders_placed: 0,
        }
    }
}

impl Render for DashboardPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let column = || div().w(px(CARD_WIDTH)).flex_none().flex().flex_col().gap(px(24.0));

        div()
            .id("dashboard")
            .size_full()
            .overflow_y_scroll()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .justify_center()
                    .gap(px(24.0))
                    .p(px(32.0))
                    .child(
                        column()
                            .child(contribution_history(&theme))
                            .child(recent_transactions(&theme))
                            .child(self.preferences(&theme, cx)),
                    )
                    .child(
                        column()
                            .child(self.payout_threshold(&theme, window, cx))
                            .child(distribute_track(&theme)),
                    )
                    .child(
                        column()
                            .child(savings_targets(&theme))
                            .child(claimable_balance(&theme))
                            .child(self.buy_investment(&theme, window, cx)),
                    ),
            )
    }
}

impl DashboardPreview {
    fn payout_threshold(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let notes = window.use_keyed_state("dashboard-payout-notes", cx, |_, cx| {
            Textarea::new(cx).placeholder("Add a note for this payout rule.")
        });

        let currency = Select::new("dashboard-currency", self.currency.clone(), self.currency_open)
            .width(px(CONTENT_WIDTH))
            .placeholder("Select a currency")
            .option(SelectOption::new("usd", "USD - US Dollar"))
            .option(SelectOption::new("eur", "EUR - Euro"))
            .option(SelectOption::new("gbp", "GBP - British Pound"))
            .option(SelectOption::new("jpy", "JPY - Japanese Yen"))
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.currency = Some(value.clone());
                this.threshold_saved = false;
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.currency_open = *open;
                cx.notify();
            }));

        let amount = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child("Minimum Payout Amount"),
                    )
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(usd(self.payout)),
                    ),
            )
            .child(
                Slider::new("dashboard-payout", self.payout)
                    .max(PAYOUT_MAX)
                    .step(50.0)
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.payout = *value;
                        this.threshold_saved = false;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(usd(0.0))
                    .child(usd(PAYOUT_MAX)),
            );

        let saved = self.threshold_saved;
        Card::new().child(
            div()
                .flex()
                .flex_col()
                .gap_6()
                .child(header(
                    theme,
                    "Payout Threshold",
                    "Set when earnings are sent to your bank.",
                    Some(
                        Button::new("dashboard-payout-close", "")
                            .icon_only()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .leading(icon(X).text_color(theme.muted_foreground))
                            .on_click(|_, _, _| {})
                            .into_any_element(),
                    ),
                ))
                .child(Field::new().label("Currency").child(currency))
                .child(amount)
                .child(Field::new().label("Notes").child(notes))
                .child(
                    Button::new("dashboard-save-threshold", if saved { "Saved" } else { "Save Threshold" })
                        .disabled(saved)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.threshold_saved = true;
                            cx.notify();
                        })),
                ),
        )
    }

    fn preferences(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        Card::new()
            .title("Preferences")
            .description("Choose how your account keeps you updated.")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .child(
                        Switch::new("dashboard-email", self.email_notifications)
                            .label("Email notifications")
                            .description("Payouts, statements and alerts.")
                            .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                                this.email_notifications = *on;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("dashboard-round-ups", self.round_ups)
                            .label("Auto-invest round-ups")
                            .description("Round purchases up to the next dollar.")
                            .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                                this.round_ups = *on;
                                cx.notify();
                            })),
                    )
                    .child(Separator::horizontal())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .text_sm()
                                    .child(div().font_weight(FontWeight::MEDIUM).child("Statement frequency"))
                                    .child(
                                        div()
                                            .text_color(theme.muted_foreground)
                                            .child(FREQUENCIES[self.frequency]),
                                    ),
                            )
                            .child(
                                FREQUENCIES.iter().fold(
                                    ToggleGroup::new("dashboard-frequency", ToggleGroupMode::Single)
                                        .variant(ToggleVariant::Outline)
                                        .size(ToggleSize::Sm)
                                        .selected([self.frequency])
                                        .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                                            // Pressing the active item would clear it; keep one chosen.
                                            if let Some(&ix) = selected.first() {
                                                this.frequency = ix;
                                                cx.notify();
                                            }
                                        })),
                                    |group, label| group.item(div().px_2().child(*label)),
                                ),
                            ),
                    ),
            )
    }

    fn buy_investment(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let amount = window.use_keyed_state("dashboard-buy-amount", cx, |_, cx| {
            TextInput::new(cx).placeholder("0.00").bare()
        });
        let empty = amount.read(cx).text().trim().is_empty();

        let order_type = Select::new("dashboard-order-type", self.order_type.clone(), self.order_open)
            .width(px(CONTENT_WIDTH))
            .option(SelectOption::new("market", "Market order"))
            .option(SelectOption::new("limit", "Limit order"))
            .option(SelectOption::new("recurring", "Recurring buy"))
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.order_type = Some(value.clone());
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.order_open = *open;
                cx.notify();
            }));

        let placed = self.orders_placed;
        Card::new()
            .title("Buy Investment")
            .description("Add to your S&P 500 index position.")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(
                        Field::new()
                            .label("Amount")
                            .child(InputGroup::new(amount.clone()).leading("$").trailing("USD")),
                    )
                    .child(Field::new().label("Order Type").child(order_type))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                Button::new("dashboard-buy", "Review Order")
                                    .disabled(empty)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.orders_placed += 1;
                                        amount.update(cx, |amount, cx| amount.set_text("", window, cx));
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_center()
                                    .text_color(theme.muted_foreground)
                                    .child(match placed {
                                        0 => SharedString::from("Orders placed after 4pm ET fill the next trading day."),
                                        1 => "1 order queued.".into(),
                                        n => format!("{n} orders queued.").into(),
                                    }),
                            ),
                    ),
            )
    }
}

fn contribution_history(theme: &Theme) -> impl IntoElement {
    Card::new()
        .title("Contribution History")
        .description("Last 6 months of activity")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    Chart::new("dashboard-contributions", ChartKind::Bar)
                        .categories(["Dec", "Jan", "Feb", "Mar", "Apr", "May"])
                        .series(ChartSeries::new(
                            "Contributions",
                            [620.0, 840.0, 710.0, 1_120.0, 960.0, 1_000.0],
                        ))
                        .height(px(160.0))
                        .y_axis(false)
                        .legend(false)
                        .format(|value| format!("${value:.0}").into()),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(stat_tile(theme, "Upcoming", "May 25, 2024", "$1,000 scheduled"))
                        .child(stat_tile(theme, "Auto-save plan", "Accelerated", "Recurring weekly")),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(Button::new("dashboard-full-report", "View Full Report").on_click(|_, _, _| {})),
                ),
        )
}

fn stat_tile(theme: &Theme, label: &'static str, value: &'static str, detail: &'static str) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded(theme.radius)
        .bg(theme.muted)
        .child(div().text_xs().text_color(theme.muted_foreground).child(label))
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(value))
        .child(div().text_xs().text_color(theme.muted_foreground).child(detail))
}

fn savings_targets(theme: &Theme) -> impl IntoElement {
    let target = |id: &'static str, label: &'static str, saved: f32, goal: f32| {
        let percent = saved / goal * 100.0;
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(theme.radius)
            .bg(theme.muted)
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.muted_foreground)
                    .child(label),
            )
            .child(div().text_2xl().font_weight(FontWeight::SEMIBOLD).child(usd(saved)))
            .child(Progress::new(percent).id(id))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("{percent:.0}% achieved"))
                    .child(format!("Target {}", usd(goal))),
            )
    };

    Card::new().child(
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(header(
                theme,
                "Savings Targets",
                "Track progress toward each goal.",
                Some(
                    Button::new("dashboard-new-goal", "New Goal")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .leading(icon(PLUS).text_color(theme.foreground))
                        .on_click(|_, _, _| {})
                        .into_any_element(),
                ),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(target("dashboard-emergency", "EMERGENCY FUND", 8_450.0, 10_000.0))
                    .child(target("dashboard-studio", "STUDIO UPGRADE", 2_150.0, 6_000.0)),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Round-ups and recurring deposits are split across active goals."),
            ),
    )
}

fn recent_transactions(theme: &Theme) -> impl IntoElement {
    let row = |glyph: &'static [u8], name: &'static str, category: &'static str, date: &'static str| {
        Item::new(name)
            .description(category)
            .size(ItemSize::Xs)
            .media(
                div()
                    .size(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius)
                    .bg(theme.muted)
                    .child(icon(glyph).text_color(theme.foreground)),
            )
            .actions(div().text_sm().text_color(theme.muted_foreground).child(date))
    };

    Card::new()
        .title("Recent Transactions")
        .description("Your latest deposits and payouts.")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(row(AUDIO_LINES, "Streaming Royalties", "Income", "May 18"))
                .child(row(LANDMARK, "Bank Transfer", "Payout", "May 15"))
                .child(row(TRENDING_UP, "Index Fund Purchase", "Investment", "May 12"))
                .child(row(CREDIT_CARD, "Studio Rental", "Expense", "May 09"))
                .child(row(WALLET, "Sync License Fee", "Income", "May 02")),
        )
}

fn distribute_track(theme: &Theme) -> impl IntoElement {
    Card::new().child(
        Empty::new("Distribute Track")
            .description("Upload your first release to send it to streaming stores and start earning.")
            .media(
                div()
                    .size(px(40.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius)
                    .bg(theme.muted)
                    .child(icon(PLUS).size(px(20.0)).text_color(theme.foreground)),
            )
            .child(
                Button::new("dashboard-create-release", "Create Release")
                    .size(ButtonSize::Sm)
                    .on_click(|_, _, _| {}),
            ),
    )
}

fn claimable_balance(theme: &Theme) -> impl IntoElement {
    // Amber reads as "pending" on every theme, so it is the one color not taken from the theme.
    let amber = hsla(38.0 / 360.0, 0.92, 0.5, 1.0);
    let line = |label: &'static str, value: &'static str| {
        div()
            .flex()
            .justify_between()
            .child(div().text_color(theme.muted_foreground).child(label))
            .child(value)
    };

    Card::new()
        .title("Claimable Balance")
        .description("Royalties ready to withdraw.")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_3xl().font_weight(FontWeight::SEMIBOLD).child("$0.00"))
                        .child(
                            Badge::new("Pending Setup")
                                .variant(BadgeVariant::Outline)
                                .leading(div().size(px(6.0)).rounded_full().bg(amber)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_4()
                        .rounded(theme.radius)
                        .bg(theme.muted)
                        .text_sm()
                        .child(line("Net Royalties", "$0.00"))
                        .child(line("Processing Fee", "-$0.00"))
                        .child(Separator::horizontal())
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .font_weight(FontWeight::MEDIUM)
                                .child("Total")
                                .child("$0.00"),
                        ),
                ),
        )
}

/// A card header with an action at its end, matching `Card`'s own title and description.
fn header(theme: &Theme, title: &'static str, description: &'static str, action: Option<AnyElement>) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                .child(div().text_sm().text_color(theme.muted_foreground).child(description)),
        )
        .children(action.map(|action| div().flex_none().child(action)))
}

/// Whole dollars with thousands separators, such as `$1,250`.
fn usd(value: f32) -> String {
    let digits = (value.max(0.0).round() as u64).to_string();
    let mut grouped = String::new();
    for (ix, digit) in digits.chars().enumerate() {
        if ix > 0 && (digits.len() - ix) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("${grouped}")
}
