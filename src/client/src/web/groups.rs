use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px, rgb};
use poker_core::{StartingHand, Tier};

use super::cards::button;
use super::theme::*;
use super::{Root, Screen};

const MAX_WIDTH: f32 = 560.;
const CELL_GAP: f32 = 2.;

fn tier_color(tier: Tier) -> u32 {
    match tier {
        Tier::Premium => TIER_PREMIUM,
        Tier::Strong => TIER_STRONG,
        Tier::Playable => TIER_PLAYABLE,
        Tier::Fold => TIER_FOLD,
    }
}

fn tier_groups(tier: Tier) -> &'static str {
    match tier {
        Tier::Premium => "groups 1-2",
        Tier::Strong => "groups 3-4",
        Tier::Playable => "groups 5-6",
        Tier::Fold => "7-8 and rest",
    }
}

fn cell(hand: StartingHand, size: f32) -> impl IntoElement {
    let group = hand
        .sklansky_group()
        .map(|g| g.to_string())
        .unwrap_or_default();
    div()
        .w(px(size))
        .h(px(size))
        .rounded_sm()
        .bg(rgb(tier_color(hand.tier())))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(size * 0.34))
                .line_height(px(size * 0.4))
                .child(hand.notation()),
        )
        .child(
            div()
                .text_color(rgb(MUTED))
                .text_size(px(size * 0.28))
                .line_height(px(size * 0.32))
                .child(group),
        )
}

impl Root {
    pub(super) fn groups_view(&mut self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let inner = width.min(MAX_WIDTH) - 2. * PAD;
        let size = ((inner - 12. * CELL_GAP) / 13.).floor();
        let rows = StartingHand::chart().map(|row| {
            div()
                .flex()
                .gap(px(CELL_GAP))
                .children(row.map(|hand| cell(hand, size)))
        });
        let legend = Tier::ALL.map(|tier| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(px(16.))
                        .h(px(16.))
                        .rounded_sm()
                        .bg(rgb(tier_color(tier))),
                )
                .child(tier.label())
                .child(div().text_color(rgb(MUTED)).child(tier_groups(tier)))
        });

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .w_full()
            .max_w(px(MAX_WIDTH))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        button("back", "Back")
                            .on_click(cx.listener(|this, _, _, cx| this.go(Screen::Start, cx))),
                    )
                    .child(div().text_lg().child("Hand groups"))
                    .child(div().min_w(px(72.))),
            )
            .child(div().flex().flex_col().gap(px(CELL_GAP)).children(rows))
            .child(
                div()
                    .text_color(rgb(MUTED))
                    .child("Suited above the pairs. Offsuit below."),
            )
            .child(div().grid().grid_cols(2).gap_2().w_full().children(legend))
            .into_any_element()
    }
}
