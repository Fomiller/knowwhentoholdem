use gpui::{AnyElement, Context, div, prelude::*, px, rgb};
use poker_core::{Card, Category};

use super::cards::{button, card, card_width, slot};
use super::theme::*;
use super::{Root, now};
use crate::drill::Street;

fn short_label(category: Category) -> &'static str {
    match category {
        Category::ThreeOfAKind => "Trips",
        Category::FourOfAKind => "Quads",
        other => other.label(),
    }
}

fn street_label(street: Street) -> &'static str {
    match street {
        Street::Preflop => "Your hand",
        Street::Flop => "Flop",
        Street::Turn => "Turn",
        Street::River => "River",
    }
}

impl Root {
    pub(super) fn read_answer(&mut self, index: usize) {
        if let Some(&category) = Category::ALL.get(index) {
            self.read.answer(category, now());
        }
    }

    pub(super) fn read_view(&mut self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let w = card_width(width);
        let drill = &self.read;
        let playing: Vec<Card> = drill
            .feedback
            .map(|fb| fb.hand.cards.to_vec())
            .unwrap_or_default();
        let ring = |c: Card, ring: u32| playing.contains(&c).then_some(ring);

        let board = (0..5).map(|i| {
            if i < drill.street.board_len() {
                let c = drill.deal.board[i];
                card(c, w, ring(c, RING_BOARD)).into_any_element()
            } else {
                slot(w).into_any_element()
            }
        });
        let hole = drill
            .deal
            .hole
            .iter()
            .map(|&c| card(c, w * 1.15, ring(c, RING_HOLE)));

        let controls = if drill.street == Street::Preflop {
            button("show-flop", "Show flop")
                .w_full()
                .text_lg()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.read.advance(&mut this.rng);
                    cx.notify();
                }))
                .into_any_element()
        } else if let Some(fb) = drill.feedback {
            let (verdict, color) = if fb.right {
                ("Right", RIGHT)
            } else {
                ("Wrong", WRONG)
            };
            let next = if drill.street == Street::River {
                "Next hand"
            } else {
                "Next street"
            };
            let mut lines = div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .w_full()
                .child(
                    div()
                        .text_xl()
                        .text_color(rgb(color))
                        .child(format!("{verdict}: {}", fb.hand.name())),
                );
            if !fb.right {
                lines = lines.child(
                    div()
                        .text_color(rgb(MUTED))
                        .child(format!("You picked {}", fb.picked.label())),
                );
            }
            lines
                .child(div().text_color(rgb(MUTED)).child(format!(
                    "{:.1}s   Streak {}",
                    fb.ms / 1000.,
                    drill.stats.streak()
                )))
                .child(
                    button("next", next)
                        .w_full()
                        .text_lg()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.read.advance(&mut this.rng);
                            cx.notify();
                        })),
                )
                .into_any_element()
        } else {
            let wide = width >= WIDE;
            div()
                .grid()
                .grid_cols(3)
                .gap_2()
                .w_full()
                .children(Category::ALL.iter().enumerate().map(|(i, &category)| {
                    let label = if wide {
                        format!("{} {}", i + 1, short_label(category))
                    } else {
                        short_label(category).to_owned()
                    };
                    button(("answer", i), label).on_click(cx.listener(move |this, _, _, cx| {
                        this.read_answer(i);
                        cx.notify();
                    }))
                }))
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .w_full()
            .max_w(px(560.))
            .child(self.top_bar("Read your hand", Some(self.read.stats.streak()), cx))
            .child(div().flex().gap(px(GAP / 2.)).children(board))
            .child(
                div()
                    .text_color(rgb(MUTED))
                    .child(street_label(self.read.street)),
            )
            .child(div().flex().gap(px(GAP)).children(hole))
            .child(controls)
            .into_any_element()
    }
}
