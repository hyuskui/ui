//! Link component
//!
//! GPUI has no router links, so a crumb is a click target: `on_select` gets the index of the
//! crumb that was clicked, for the app to navigate.
//! @order 5

use gpui::{prelude::*, Context, Window};

use crate::ui::breadcrumb::Breadcrumb;

const TRAIL: [&str; 3] = ["Home", "Components", "Breadcrumb"];

#[derive(Default)]
pub struct BreadcrumbLink {
    visited: Option<usize>,
}

impl Render for BreadcrumbLink {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TRAIL
            .into_iter()
            .fold(Breadcrumb::new("breadcrumb-link"), |trail, crumb| trail.item(crumb))
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.visited = Some(*ix);
                cx.notify();
            }))
    }
}
