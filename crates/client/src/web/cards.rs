use gpui::{Div, FontWeight, Stateful, div, prelude::*, px, rgb};
use poker_core::Card;

use super::theme::*;

pub fn card_width(viewport_width: f32) -> f32 {
    ((viewport_width - 2. * PAD - 4. * GAP) / 5.).min(84.)
}

pub fn card(card: Card, width: f32, ring: Option<u32>) -> Div {
    let color = if card.suit.is_red() { RED } else { BLACK };
    let face = div()
        .w(px(width))
        .h(px(width * 1.4))
        .rounded_lg()
        .bg(rgb(CARD))
        .border_1()
        .border_color(rgb(CARD_EDGE))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .text_color(rgb(color))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(width * 0.38))
        .line_height(px(width * 0.48))
        .child(card.rank.char().to_string())
        .child(card.suit.symbol().to_string());
    match ring {
        Some(ring) => div().p(px(3.)).rounded_xl().bg(rgb(ring)).child(face),
        None => div().p(px(3.)).child(face),
    }
}

pub fn slot(width: f32) -> Div {
    div().p(px(3.)).child(
        div()
            .w(px(width))
            .h(px(width * 1.4))
            .rounded_lg()
            .bg(rgb(SLOT)),
    )
}

pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
) -> Stateful<Div> {
    div()
        .id(id)
        .min_h(px(MIN_TAP))
        .px_3()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .bg(rgb(BUTTON))
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(BUTTON_HOVER)))
        .active(|s| s.bg(rgb(BUTTON_ACTIVE)))
        .child(label.into())
}
