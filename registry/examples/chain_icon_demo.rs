use gpui::{div, prelude::*, px, App, Window};

use crate::ui::chains::Chain;
use crate::theme::ActiveTheme;
use crate::ui::chain_icon::ChainIcon;

pub fn chain_icon_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_8()
        .child(
            div()
                .grid()
                .grid_cols(6)
                .gap_x_6()
                .gap_y_4()
                .children(Chain::ALL.map(|chain| {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .child(ChainIcon::new(chain).size(px(32.0)))
                        .child(div().text_xs().text_color(muted).child(chain.name()))
                })),
        )
        // Monochrome, in the text color.
        .child(
            div()
                .flex()
                .gap_3()
                .children(Chain::ALL[..8].iter().map(|chain| ChainIcon::new(*chain).mono())),
        )
}
