use gpui::{
    canvas, div, point, prelude::*, px, AnyElement, App, Bounds, FontWeight, Hsla, LineCap,
    LineJoin, PathBuilder, PathStyle, Pixels, Point, SharedString, StrokeOptions, Window,
};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

/// Lucide icons shadcn/ui pairs with alerts, drawn as paths so no icon font or asset is needed.
#[derive(Clone, Copy, PartialEq)]
pub enum AlertIcon {
    CircleCheck,
    CircleAlert,
    Info,
    TriangleAlert,
}

enum Icon {
    Builtin(AlertIcon),
    Custom(AnyElement),
}

#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    variant: AlertVariant,
    icon: Option<Icon>,
    action: Option<AnyElement>,
    colors: AlertColors,
}

/// Overrides for an alert's palette; unset fields keep the variant's colors.
#[derive(Clone, Copy, Default)]
struct AlertColors {
    background: Option<Hsla>,
    border: Option<Hsla>,
    foreground: Option<Hsla>,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: AlertVariant::default(),
            icon: None,
            action: None,
            colors: AlertColors::default(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// A built-in icon, drawn in the alert's text color.
    pub fn icon(mut self, icon: AlertIcon) -> Self {
        self.icon = Some(Icon::Builtin(icon));
        self
    }

    /// Any 16x16 element in place of a built-in icon.
    pub fn custom_icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(Icon::Custom(icon.into_any_element()));
        self
    }

    /// An element, usually a small button, pinned to the alert's top-right corner.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Replaces the card background, for alerts tinted outside the theme such as a warning.
    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.colors.background = Some(color.into());
        self
    }

    /// Replaces the border color.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.colors.border = Some(color.into());
        self
    }

    /// Replaces the color of the title and icon; the description uses it at 90% opacity.
    pub fn foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.colors.foreground = Some(color.into());
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, body) = match (self.colors.foreground, self.variant) {
            (Some(fg), _) => (fg, fg.opacity(0.9)),
            (None, AlertVariant::Default) => (theme.card_foreground, theme.muted_foreground),
            (None, AlertVariant::Destructive) => (theme.destructive, theme.destructive.opacity(0.9)),
        };

        let text = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .text_color(fg)
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.title),
            )
            .when_some(self.description, |this, description| {
                this.child(div().text_color(body).child(description))
            });

        div()
            .w_full()
            .flex()
            .items_start()
            .gap(px(12.0))
            .px(px(16.0))
            .py(px(12.0))
            .rounded(theme.radius)
            .border_1()
            .border_color(self.colors.border.unwrap_or(theme.border))
            .bg(self.colors.background.unwrap_or(theme.card))
            .text_sm()
            .when_some(self.icon, |this, icon| {
                // Nudged down 2px to sit on the title's first line, as shadcn's translate-y-0.5.
                this.child(div().flex_none().size(px(16.0)).mt(px(2.0)).child(match icon {
                    Icon::Builtin(icon) => lucide(icon, fg).into_any_element(),
                    Icon::Custom(element) => element,
                }))
            })
            .child(text)
            .when_some(self.action, |this, action| this.child(div().flex_none().child(action)))
    }
}

/// Strokes a Lucide icon (24x24 grid, 2px round strokes) scaled to the element's bounds.
fn lucide(icon: AlertIcon, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let unit = bounds.size.width / 24.0;
            let at = |x: f32, y: f32| point(bounds.origin.x + unit * x, bounds.origin.y + unit * y);
            let mut path = PathBuilder::stroke(unit * 2.0).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: (unit * 2.0).as_f32(),
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            }));
            let circle = |path: &mut PathBuilder, r: f32| {
                let radii = point(unit * r, unit * r);
                path.move_to(at(12.0 - r, 12.0));
                path.arc_to(radii, px(0.0), false, true, at(12.0 + r, 12.0));
                path.arc_to(radii, px(0.0), false, true, at(12.0 - r, 12.0));
                path.close();
            };
            let line = |path: &mut PathBuilder, points: &[(f32, f32)]| {
                let mut points = points.iter().map(|&(x, y)| at(x, y));
                if let Some(first) = points.next() {
                    path.move_to(first);
                    points.for_each(|p: Point<Pixels>| path.line_to(p));
                }
            };

            match icon {
                AlertIcon::CircleCheck => {
                    circle(&mut path, 10.0);
                    line(&mut path, &[(9.0, 12.0), (11.0, 14.0), (15.0, 10.0)]);
                }
                AlertIcon::CircleAlert => {
                    circle(&mut path, 10.0);
                    line(&mut path, &[(12.0, 8.0), (12.0, 12.0)]);
                    line(&mut path, &[(12.0, 16.0), (12.01, 16.0)]);
                }
                AlertIcon::Info => {
                    circle(&mut path, 10.0);
                    line(&mut path, &[(12.0, 16.0), (12.0, 12.0)]);
                    line(&mut path, &[(12.0, 8.0), (12.01, 8.0)]);
                }
                AlertIcon::TriangleAlert => {
                    // Lucide's triangle-alert with its rounded corners simplified to joins.
                    line(&mut path, &[(10.3, 3.9), (1.8, 18.0), (2.6, 20.5), (21.4, 20.5), (22.2, 18.0), (13.7, 3.9), (10.3, 3.9)]);
                    path.close();
                    line(&mut path, &[(12.0, 9.0), (12.0, 13.0)]);
                    line(&mut path, &[(12.0, 17.0), (12.01, 17.0)]);
                }
            }

            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}
