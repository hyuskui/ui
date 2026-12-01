//! Tooltip
//!
//! A chart tooltip has a label, a name, an indicator and a value. Leave out the label or the
//! indicator, or draw the indicator as a dot, a line or a dashed line.
//! @order 6
//! @height 288

use std::f32::consts::PI;

use gpui::{div, prelude::*, px, radians, rgb, size, svg, App, FontWeight, Hsla, Transformation, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{ChartTooltipContent, Indicator};

/// shadcn's hand-drawn arrows, pointing at each part.
const LABEL_ARROW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 193 40" fill="black"><path d="M173.928 21.13C115.811 44.938 58.751 45.773 0 26.141c4.227-4.386 7.82-2.715 10.567-1.88 21.133 5.64 42.9 6.266 64.457 7.101 31.066 1.253 60.441-5.848 89.183-17.335 1.268-.418 2.325-1.253 4.861-2.924-14.582-2.924-29.165 2.089-41.845-3.76.212-.835.212-1.879.423-2.714 9.51-.627 19.231-1.253 28.742-2.089 9.51-.835 18.808-1.88 28.318-2.506 6.974-.418 9.933 2.924 7.397 9.19-3.17 8.145-7.608 15.664-11.623 23.391-.423.836-1.057 1.88-1.902 2.298-2.325.835-4.65 1.044-7.186 1.67-.422-2.088-1.479-4.386-1.268-6.265.423-2.506 1.902-4.595 3.804-9.19Z"/></svg>"#;
const NAME_ARROW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 122 148" fill="black"><path d="M0 2.65c6.15-4.024 12.299-2.753 17.812-.847a115.56 115.56 0 0 1 21.84 10.59C70.4 32.727 88.849 61.744 96.483 97.54c1.908 9.108 2.544 18.639 3.817 29.017 8.481-4.871 12.934-14.402 21.416-19.909 1.061 4.236-1.06 6.989-2.756 9.319-6.998 9.531-14.207 19.062-21.63 28.382-3.604 4.448-6.36 4.871-10.177 1.059-8.058-7.837-12.935-17.368-14.42-28.382 0-.424.636-1.059 1.485-2.118 9.118 2.33 6.997 13.979 14.843 18.215 3.393-14.614.848-28.593-2.969-42.149-4.029-14.19-9.33-27.746-17.812-39.82-8.27-11.86-18.66-21.392-30.11-30.287C26.93 11.758 14.207 6.039 0 2.65Z"/></svg>"#;
const INDICATOR_ARROW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 75 175" fill="black"><path d="M20.187 175c-4.439-2.109-7.186-2.531-8.032-4.008-3.17-5.484-6.763-10.968-8.454-17.084-5.073-16.242-4.439-32.694-1.057-49.146 5.707-28.053 18.388-52.942 34.24-76.565 1.692-2.531 3.171-5.063 4.862-7.805 0-.21-.211-.632-.634-1.265-4.65 1.265-9.511 2.53-14.161 3.585-2.537.422-5.496.422-8.032-.421-1.48-.422-3.593-2.742-3.593-4.219 0-1.898 1.48-4.218 2.747-5.906 1.057-1.054 2.96-1.265 4.65-1.687C35.406 7.315 48.088 3.729 60.98.776c10.99-2.53 14.584 1.055 13.95 11.812-.634 11.18-.846 22.358-1.268 33.326-.212 3.375-.846 6.96-1.268 10.757-8.878-4.007-8.878-4.007-12.048-38.177C47.03 33.259 38.153 49.289 29.91 65.741 21.667 82.193 16.17 99.49 13.212 117.84c-2.959 18.984.634 36.912 6.975 57.161Z"/></svg>"#;

/// The docs page's `--chart-1` to `--chart-4`.
fn chart(n: usize) -> Hsla {
    rgb([0x8ec5ff, 0x2b7fff, 0x155dfc, 0x1447e6][n - 1]).into()
}

pub fn chart_tooltip_anatomy(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let note = |text: &'static str, left: f32, top: f32| {
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .text_sm()
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg)
            .child(text)
    };
    let at = |left: f32, top: f32, child: ChartTooltipContent| div().absolute().left(px(left)).top(px(top)).child(child);

    // Positions as measured on shadcn's 448×274 grid of four 224×137 cells.
    div()
        .relative()
        .w(px(448.0))
        .h(px(274.0))
        .child(note("Label", -35.0, 45.0))
        .child(svg().data(LABEL_ARROW).absolute().left(px(5.0)).top(px(50.0)).w(px(50.0)).h(px(12.0)).text_color(fg))
        .child(at(
            48.0,
            35.5,
            ChartTooltipContent::new()
                .label("Page Views")
                .row("Desktop", "186", chart(1))
                .row("Mobile", "80", chart(2))
                .width(px(128.0)),
        ))
        .child(note("Name", 346.0, 0.0))
        .child(
            svg()
                .data(NAME_ARROW)
                .absolute()
                .left(px(309.0))
                .top(px(10.0))
                .w(px(35.0))
                .h(px(42.0))
                .text_color(fg)
                .with_transformation(Transformation::scale(size(-1.0, 1.0))),
        )
        .child(at(
            272.0,
            46.5,
            ChartTooltipContent::new()
                .row("Chrome", "1,286", chart(3))
                .row("Firefox", "1,000", chart(4))
                .indicator(Indicator::Dashed)
                .width(px(128.0)),
        ))
        .child(at(
            40.0,
            183.5,
            ChartTooltipContent::new()
                .label("Page Views")
                .row("Desktop", "12,486", chart(3))
                .indicator(Indicator::Line)
                .width(px(144.0)),
        ))
        .child(note("Indicator", 274.0, 197.0))
        .child(at(
            240.0,
            153.0,
            ChartTooltipContent::new().row("Chrome", "1,286", chart(1)).width(px(128.0)),
        ))
        .child(
            svg()
                .data(INDICATOR_ARROW)
                .absolute()
                .left(px(254.0))
                .top(px(175.0))
                .w(px(15.0))
                .h(px(34.0))
                .text_color(fg)
                .with_transformation(Transformation::rotate(radians(-40.0 * PI / 180.0))),
        )
}
