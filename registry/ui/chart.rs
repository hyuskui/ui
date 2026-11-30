//! Bar, line and area charts drawn natively. shadcn/ui wraps Recharts; GPUI has no charting
//! library, so this file scales the axis, paints shapes on a `canvas()` and lays text out as
//! ordinary divs around it.

use std::rc::Rc;

use gpui::{
    canvas, div, fill, point, prelude::*, px, relative, App, Bounds, ElementId, FontWeight, Hsla, LineCap,
    LineJoin, PathBuilder, PathStyle, Pixels, SharedString, StrokeOptions, Window,
};

use crate::theme::ActiveTheme;

const MONO: &str = "Geist Mono";
const Y_AXIS_WIDTH: Pixels = px(40.0);
/// About how many y-axis ticks to aim for; the "nice" step decides the exact count.
const TICKS: usize = 5;
/// Share of each category's band left empty on either side of its bars, as Recharts' 10% gap.
const BAND_GAP: f32 = 0.1;
const BAR_GAP: f32 = 4.0;
const BAR_RADIUS: Pixels = px(4.0);
const LINE_WIDTH: f32 = 2.0;
const AREA_OPACITY: f32 = 0.4;
const DOT_SIZE: f32 = 10.0;
/// Text is 12px on a 16px line; labels are centered on their tick by half of that.
const LABEL_HALF_HEIGHT: Pixels = px(8.0);

type Formatter = Rc<dyn Fn(f64) -> SharedString + 'static>;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ChartKind {
    /// Vertical bars, grouped side by side when there are several series.
    #[default]
    Bar,
    /// A smooth line per series.
    Line,
    /// A smooth line per series with the area down to zero filled in.
    Area,
}

/// One named row of values, one value per category. Missing or non-finite values are skipped.
pub struct ChartSeries {
    label: SharedString,
    values: Vec<f64>,
    color: Option<Hsla>,
}

impl ChartSeries {
    pub fn new(label: impl Into<SharedString>, values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            label: label.into(),
            values: values.into_iter().collect(),
            color: None,
        }
    }

    /// Overrides the series color. Pass a theme token (`cx.theme().ring`) so dark mode follows.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

/// A chart with a y-axis, gridlines, category labels, a legend and a tooltip that lists every
/// series' value at the hovered category.
#[derive(IntoElement)]
pub struct Chart {
    id: ElementId,
    kind: ChartKind,
    categories: Vec<SharedString>,
    series: Vec<ChartSeries>,
    height: Pixels,
    y_axis: bool,
    legend: bool,
    format: Option<Formatter>,
}

impl Chart {
    pub fn new(id: impl Into<ElementId>, kind: ChartKind) -> Self {
        Self {
            id: id.into(),
            kind,
            categories: Vec::new(),
            series: Vec::new(),
            height: px(200.0),
            y_axis: true,
            legend: true,
            format: None,
        }
    }

    /// The x-axis labels. Their count sets how many values of each series are shown.
    pub fn categories<S: Into<SharedString>>(mut self, categories: impl IntoIterator<Item = S>) -> Self {
        self.categories = categories.into_iter().map(Into::into).collect();
        self
    }

    pub fn series(mut self, series: ChartSeries) -> Self {
        self.series.push(series);
        self
    }

    /// Height of the plot area, not counting the axis labels and legend. 200px by default.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// Shows the value labels on the left. On by default.
    pub fn y_axis(mut self, y_axis: bool) -> Self {
        self.y_axis = y_axis;
        self
    }

    /// Shows the series names under the chart. On by default.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    /// Formats values on the y-axis and in the tooltip, e.g. as currency.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }
}

/// A y-axis range whose ends and step are round numbers (1, 2 or 5 times a power of ten).
#[derive(Clone, Copy)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
}

impl Scale {
    fn nice(lo: f64, hi: f64) -> Self {
        // Bars and areas grow from zero, so zero is always on the axis.
        let (lo, hi) = (lo.min(0.0), hi.max(0.0));
        // Empty or all-zero data still gets a usable 0..1 axis instead of dividing by zero.
        let (lo, hi) = if hi > lo { (lo, hi) } else { (0.0, 1.0) };
        let step = nice_number(nice_number(hi - lo, false) / (TICKS - 1) as f64, true);
        Self {
            min: (lo / step).floor() * step,
            max: (hi / step).ceil() * step,
            step,
        }
    }

    /// Distance from the top of the plot as a fraction of its height.
    fn ratio(&self, value: f64) -> f32 {
        ((self.max - value) / (self.max - self.min)) as f32
    }

    fn ticks(&self) -> Vec<f64> {
        let count = ((self.max - self.min) / self.step).round() as usize;
        // Snapped to the step's decimals, so a custom `format` never sees `0.6000000000000001`.
        let unit = 10f64.powi(self.decimals() as i32);
        (0..=count)
            .map(|k| ((self.min + self.step * k as f64) * unit).round() / unit + 0.0)
            .collect()
    }

    fn decimals(&self) -> usize {
        (-self.step.log10().floor()).clamp(0.0, 6.0) as usize
    }

    /// Enough decimals to tell ticks apart, and no float noise like `0.30000000000000004`.
    fn label(&self, value: f64) -> SharedString {
        let decimals = self.decimals();
        // Rounding can leave `-0`, which would print with a minus sign.
        let value = if value.abs() < self.step * 1e-9 {
            0.0
        } else {
            value
        };
        format!("{value:.decimals$}").into()
    }
}

fn nice_number(x: f64, round: bool) -> f64 {
    let exponent = x.log10().floor();
    let fraction = x / 10f64.powf(exponent);
    let nice = if round {
        match fraction {
            f if f < 1.5 => 1.0,
            f if f < 3.0 => 2.0,
            f if f < 7.0 => 5.0,
            _ => 10.0,
        }
    } else {
        match fraction {
            f if f <= 1.0 => 1.0,
            f if f <= 2.0 => 2.0,
            f if f <= 5.0 => 5.0,
            _ => 10.0,
        }
    };
    nice * 10f64.powf(exponent)
}

/// Tangents for a monotone cubic curve (Fritsch-Carlson), the shape Recharts calls
/// `monotone`: smooth, but never overshooting above a peak or below zero between points.
fn monotone_tangents(points: &[(f32, f32)]) -> Vec<f32> {
    let n = points.len();
    let mut tangents = vec![0.0; n];
    if n < 2 {
        return tangents;
    }
    let slopes: Vec<f32> = points
        .windows(2)
        .map(|w| {
            let dx = w[1].0 - w[0].0;
            if dx == 0.0 {
                0.0
            } else {
                (w[1].1 - w[0].1) / dx
            }
        })
        .collect();
    tangents[0] = slopes[0];
    tangents[n - 1] = slopes[n - 2];
    for i in 1..n - 1 {
        tangents[i] = if slopes[i - 1] * slopes[i] <= 0.0 {
            0.0
        } else {
            (slopes[i - 1] + slopes[i]) / 2.0
        };
    }
    for (i, &slope) in slopes.iter().enumerate() {
        if slope == 0.0 {
            tangents[i] = 0.0;
            tangents[i + 1] = 0.0;
            continue;
        }
        let (a, b) = (tangents[i] / slope, tangents[i + 1] / slope);
        let length = a.hypot(b);
        if length > 3.0 {
            let t = 3.0 / length;
            tangents[i] = t * a * slope;
            tangents[i + 1] = t * b * slope;
        }
    }
    tangents
}

/// Continues `builder` from `points[0]` through the rest of `points` along a monotone curve.
fn trace_curve(builder: &mut PathBuilder, points: &[(f32, f32)]) {
    let tangents = monotone_tangents(points);
    for i in 0..points.len().saturating_sub(1) {
        let ((x0, y0), (x1, y1)) = (points[i], points[i + 1]);
        let third = (x1 - x0) / 3.0;
        builder.cubic_bezier_to(
            point(px(x1), px(y1)),
            point(px(x0 + third), px(y0 + tangents[i] * third)),
            point(px(x1 - third), px(y1 - tangents[i + 1] * third)),
        );
    }
}

/// Splits a series into runs of consecutive present values, so a missing value breaks the line.
fn runs(values: &[Option<f64>]) -> Vec<Vec<(usize, f64)>> {
    let mut runs = vec![Vec::new()];
    for (i, value) in values.iter().enumerate() {
        match value {
            Some(v) => runs.last_mut().map_or((), |run| run.push((i, *v))),
            None => runs.push(Vec::new()),
        }
    }
    runs.retain(|run| !run.is_empty());
    runs
}

impl RenderOnce for Chart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Which category the pointer is over is transient pointer state no parent needs to own,
        // so the chart keeps it itself, as `Tooltip` does.
        let hover = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<usize>);
        let theme = cx.theme();
        let count = self.categories.len();
        let hovered = hover.read(cx).filter(|&ix| ix < count);

        let palette = [
            theme.primary,
            theme.ring,
            theme.muted_foreground,
            theme.destructive,
        ];
        let colors: Vec<Hsla> = self
            .series
            .iter()
            .enumerate()
            .map(|(ix, series)| series.color.unwrap_or(palette[ix % palette.len()]))
            .collect();
        let values: Vec<Vec<Option<f64>>> = self
            .series
            .iter()
            .map(|series| {
                (0..count)
                    .map(|ix| series.values.get(ix).copied().filter(|v| v.is_finite()))
                    .collect()
            })
            .collect();
        let (lo, hi) = values
            .iter()
            .flatten()
            .flatten()
            .fold((0.0f64, 0.0f64), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        let scale = Scale::nice(lo, hi);
        let ticks = scale.ticks();
        let format = self.format.clone();
        let label = move |value: f64| match &format {
            Some(format) => format(value),
            None => scale.label(value),
        };
        let value_text = {
            let format = self.format.clone();
            move |value: f64| match &format {
                Some(format) => format(value),
                None => SharedString::from(format!("{value}")),
            }
        };

        let height = self.height;
        let kind = self.kind;
        let (grid, highlight, background) = (theme.border, theme.muted, theme.background);

        let plot = {
            let (values, colors, ticks) = (values.clone(), colors.clone(), ticks.clone());
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    if count == 0 {
                        return;
                    }
                    let ox = f32::from(bounds.origin.x);
                    let oy = f32::from(bounds.origin.y);
                    let width = f32::from(bounds.size.width);
                    let plot_height = f32::from(bounds.size.height);
                    let band = width / count as f32;
                    let y = |value: f64| oy + plot_height * scale.ratio(value);
                    let center = |ix: usize| ox + band * (ix as f32 + 0.5);
                    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| {
                        Bounds::from_corners(point(px(x0), px(y0)), point(px(x1), px(y1)))
                    };

                    for &tick in &ticks {
                        // The bottom gridline would otherwise fall just outside the plot.
                        let top = y(tick).min(oy + plot_height - 1.0);
                        window.paint_quad(fill(rect(ox, top, ox + width, top + 1.0), grid));
                    }

                    if let Some(ix) = hovered {
                        let x = ox + band * ix as f32;
                        match kind {
                            ChartKind::Bar => {
                                window.paint_quad(fill(rect(x, oy, x + band, oy + plot_height), highlight))
                            }
                            ChartKind::Line | ChartKind::Area => {
                                let x = center(ix).floor();
                                window.paint_quad(fill(rect(x, oy, x + 1.0, oy + plot_height), grid))
                            }
                        }
                    }

                    match kind {
                        ChartKind::Bar => {
                            let groups = values.len().max(1) as f32;
                            let group = band * (1.0 - 2.0 * BAND_GAP);
                            let bar = ((group - BAR_GAP * (groups - 1.0)) / groups).max(1.0);
                            for (s, series) in values.iter().enumerate() {
                                for (ix, value) in series.iter().enumerate() {
                                    let Some(value) = *value else { continue };
                                    let x =
                                        ox + band * ix as f32 + band * BAND_GAP + (bar + BAR_GAP) * s as f32;
                                    let (top, bottom) = (y(value.max(0.0)), y(value.min(0.0)));
                                    window.paint_quad(
                                        fill(rect(x, top, x + bar, bottom), colors[s])
                                            .corner_radii(BAR_RADIUS),
                                    );
                                }
                            }
                        }
                        ChartKind::Line | ChartKind::Area => {
                            let zero = y(0.0);
                            let curves: Vec<Vec<Vec<(f32, f32)>>> = values
                                .iter()
                                .map(|series| {
                                    runs(series)
                                        .into_iter()
                                        .map(|run| {
                                            run.into_iter().map(|(ix, v)| (center(ix), y(v))).collect()
                                        })
                                        .collect()
                                })
                                .collect();

                            // All fills go down before any line, so no area covers another series' line.
                            if kind == ChartKind::Area {
                                for (s, runs) in curves.iter().enumerate() {
                                    for points in runs {
                                        let (Some(first), Some(last)) = (points.first(), points.last())
                                        else {
                                            continue;
                                        };
                                        let mut builder = PathBuilder::fill();
                                        builder.move_to(point(px(first.0), px(zero)));
                                        builder.line_to(point(px(first.0), px(first.1)));
                                        trace_curve(&mut builder, points);
                                        builder.line_to(point(px(last.0), px(zero)));
                                        builder.close();
                                        if let Ok(path) = builder.build() {
                                            window.paint_path(path, colors[s].opacity(AREA_OPACITY));
                                        }
                                    }
                                }
                            }

                            for (s, runs) in curves.iter().enumerate() {
                                for points in runs {
                                    let Some(first) = points.first() else { continue };
                                    let mut builder =
                                        PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
                                            line_width: LINE_WIDTH,
                                            line_cap: LineCap::Round,
                                            line_join: LineJoin::Round,
                                            ..Default::default()
                                        }));
                                    builder.move_to(point(px(first.0), px(first.1)));
                                    trace_curve(&mut builder, points);
                                    if let Ok(path) = builder.build() {
                                        window.paint_path(path, colors[s]);
                                    }
                                }
                            }

                            if let Some(ix) = hovered {
                                for (s, series) in values.iter().enumerate() {
                                    let Some(value) = series[ix] else { continue };
                                    let (cx, cy) = (center(ix), y(value));
                                    let half = DOT_SIZE / 2.0;
                                    window.paint_quad(
                                        fill(rect(cx - half, cy - half, cx + half, cy + half), colors[s])
                                            .corner_radii(px(half))
                                            .border_widths(px(2.0))
                                            .border_color(background),
                                    );
                                }
                            }
                        }
                    }
                },
            )
            .absolute()
            .size_full()
        };

        // Leave and enter events between neighboring bands arrive in no fixed order, so a band
        // only clears the hover if it still owns it.
        let bands = div().absolute().size_full().flex().children((0..count).map(|ix| {
            let hover = hover.clone();
            div()
                .id(("chart-band", ix))
                .flex_1()
                .h_full()
                .on_hover(move |hovered, _, cx| {
                    hover.update(cx, |current, cx| {
                        let next = match (*hovered, *current) {
                            (true, _) => Some(ix),
                            (false, Some(owner)) if owner == ix => None,
                            (false, other) => other,
                        };
                        if *current != next {
                            *current = next;
                            cx.notify();
                        }
                    });
                })
        }));

        let tooltip = hovered.map(|ix| {
            let center = (ix as f32 + 0.5) / count as f32;
            // Beside the band rather than under the pointer, so it never takes the hover, and
            // flipped to the left in the right half so it stays inside the chart.
            let flip = center > 0.5;
            let rows =
                self.series
                    .iter()
                    .zip(&values)
                    .zip(&colors)
                    .filter_map(|((series, values), color)| {
                        let value = values[ix]?;
                        Some(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().size(px(10.0)).flex_none().rounded(px(2.0)).bg(*color))
                                .child(
                                    div()
                                        .flex_1()
                                        .text_color(theme.muted_foreground)
                                        .child(series.label.clone()),
                                )
                                .child(
                                    div()
                                        .pl_2()
                                        .font_family(MONO)
                                        .text_color(theme.foreground)
                                        .child(value_text(value)),
                                ),
                        )
                    });
            let card = div()
                .absolute()
                .top(px(8.0))
                .map(|this| {
                    if flip {
                        this.right(px(12.0))
                    } else {
                        this.left(px(12.0))
                    }
                })
                .min_w(px(128.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .px(px(10.0))
                .py(px(6.0))
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .shadow_lg()
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.foreground)
                        .child(self.categories[ix].clone()),
                )
                .children(rows);
            // A zero-width anchor at the band's center; the card hangs off one side of it.
            div()
                .absolute()
                .top_0()
                .left(relative(center))
                .w(px(0.0))
                .child(card)
        });

        let y_labels = self.y_axis.then(|| {
            div()
                .relative()
                .flex_none()
                .w(Y_AXIS_WIDTH)
                .h(height)
                .children(ticks.iter().map(|&tick| {
                    div()
                        .absolute()
                        .right_0()
                        .pr_2()
                        .whitespace_nowrap()
                        .top(height * scale.ratio(tick) - LABEL_HALF_HEIGHT)
                        .child(label(tick))
                }))
        });

        let x_labels = div()
            .flex()
            .pt_2()
            .when(self.y_axis, |this| this.pl(Y_AXIS_WIDTH))
            .children(self.categories.iter().map(|category| {
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .justify_center()
                    .child(category.clone())
            }));

        let legend = self.legend.then(|| {
            div()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap_4()
                .pt_3()
                .when(self.y_axis, |this| this.pl(Y_AXIS_WIDTH))
                .children(self.series.iter().zip(&colors).map(|(series, color)| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_color(theme.foreground)
                        .child(div().size(px(8.0)).flex_none().rounded(px(2.0)).bg(*color))
                        .child(series.label.clone())
                }))
        });

        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .text_xs()
            .line_height(px(16.0))
            .text_color(theme.muted_foreground)
            .child(
                div().flex().children(y_labels).child(
                    div()
                        .relative()
                        .flex_1()
                        .h(height)
                        .child(plot)
                        .child(bands)
                        .children(tooltip),
                ),
            )
            .child(x_labels)
            .children(legend)
    }
}
