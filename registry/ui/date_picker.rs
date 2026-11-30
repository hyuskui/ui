use std::rc::Rc;

use gpui::{div, prelude::*, px, svg, App, ElementId, Pixels, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::calendar::{Calendar, CivilDate, Weekday, CALENDAR_WIDTH};
use crate::ui::popover::{Align, Popover, Side};

/// Lucide's `calendar`. GPUI paints SVGs as a mask tinted with the text color.
const CALENDAR_ICON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/></svg>"#;

type DateHandler = Rc<dyn Fn(&CivilDate, &mut Window, &mut App) + 'static>;
type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A button showing the chosen date that opens a calendar in a popover. The parent view owns
/// `open`, the selected date and the month the calendar shows; picking a day closes it.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    open: bool,
    selected: Option<CivilDate>,
    month: CivilDate,
    today: Option<CivilDate>,
    week_starts_on: Weekday,
    placeholder: SharedString,
    width: Pixels,
    on_select: Option<DateHandler>,
    on_open_change: Option<OpenHandler>,
    on_month_change: Option<DateHandler>,
}

impl DatePicker {
    /// `month` is any day in the month the calendar shows when open.
    pub fn new(
        id: impl Into<ElementId>,
        open: bool,
        selected: Option<CivilDate>,
        month: CivilDate,
    ) -> Self {
        Self {
            id: id.into(),
            open,
            selected,
            month,
            today: None,
            week_starts_on: Weekday::default(),
            placeholder: "Pick a date".into(),
            width: px(240.0),
            on_select: None,
            on_open_change: None,
            on_month_change: None,
        }
    }

    pub fn today(mut self, today: Option<CivilDate>) -> Self {
        self.today = today;
        self
    }

    pub fn week_starts_on(mut self, weekday: Weekday) -> Self {
        self.week_starts_on = weekday;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The trigger's width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Receives the picked day. The picker then asks to close through `on_open_change`.
    pub fn on_select(mut self, handler: impl Fn(&CivilDate, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Receives the first day of the month to show next.
    pub fn on_month_change(
        mut self,
        handler: impl Fn(&CivilDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_month_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();

        let (label, label_color) = match self.selected {
            Some(date) => (
                SharedString::from(format!("{} {}, {}", date.month_name(), date.day, date.year)),
                theme.foreground,
            ),
            None => (self.placeholder, theme.muted_foreground),
        };

        // Styled like an outline button; `Button` takes only a text label, not an icon.
        let trigger = div()
            .flex()
            .items_center()
            .gap_2()
            .w(self.width)
            .h(px(36.0))
            .px(px(12.0))
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.input)
            .bg(theme.background)
            .shadow_xs()
            .text_sm()
            .text_color(label_color)
            .cursor_pointer()
            .hover(|style| style.bg(theme.accent))
            .child(svg().data(CALENDAR_ICON).flex_none().size(px(16.0)).text_color(label_color))
            .child(label);

        let on_select = self.on_select;
        let close = self.on_open_change.clone();
        let mut calendar = Calendar::new("calendar", self.month)
            .today(self.today)
            .week_starts_on(self.week_starts_on)
            .selected(self.selected)
            .on_select(move |date, window, cx| {
                if let Some(handler) = &on_select {
                    handler(date, window, cx);
                }
                if let Some(close) = &close {
                    close(&false, window, cx);
                }
            });
        if let Some(handler) = self.on_month_change {
            calendar = calendar.on_month_change(move |month, window, cx| handler(month, window, cx));
        }

        let mut popover = Popover::new(self.id, self.open)
            .side(Side::Bottom)
            .align(Align::Start)
            // The calendar plus the popover's 1px border on each side.
            .width(CALENDAR_WIDTH + px(2.0))
            .padded(false)
            .trigger(trigger)
            .child(calendar);
        if let Some(handler) = self.on_open_change {
            popover = popover.on_open_change(move |open, window, cx| handler(open, window, cx));
        }
        popover
    }
}
