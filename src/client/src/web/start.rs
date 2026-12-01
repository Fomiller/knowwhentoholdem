use gpui::{AnyElement, Context, div, prelude::*, px, rgb};
use poker_core::Tier;

use super::cards::{button, card, card_width};
use super::theme::*;
use super::{Root, Screen, now};
use crate::drill::start_feedback_text;

impl Root {
    pub(super) fn start_answer(&mut self, index: usize) {
        if let Some(&tier) = Tier::ALL.get(index) {
            self.start.answer(tier, now());
        }
    }

    pub(super) fn start_view(&mut self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let w = card_width(width) * 1.4;
        let drill = &self.start;
        let hole = drill.cards.iter().map(|&c| card(c, w, None));

        let controls = if let Some(fb) = drill.feedback {
            let color = if fb.right { RIGHT } else { WRONG };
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
                        .child(start_feedback_text(drill.hand, &fb)),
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
                    button("next", "Next hand")
                        .w_full()
                        .text_lg()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.start.advance(&mut this.rng);
                            cx.notify();
                        })),
                )
                .into_any_element()
        } else {
            let wide = width >= WIDE;
            div()
                .grid()
                .grid_cols(2)
                .gap_2()
                .w_full()
                .children(Tier::ALL.iter().enumerate().map(|(i, &tier)| {
                    let label = if wide {
                        format!("{} {}", i + 1, tier.label())
                    } else {
                        tier.label().to_owned()
                    };
                    button(("tier", i), label).text_lg().on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.start_answer(i);
                            cx.notify();
                        },
                    ))
                }))
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_6()
            .w_full()
            .max_w(px(480.))
            .child(self.top_bar("Starting hands", Some(self.start.stats.streak()), cx))
            .child(div().flex().gap(px(GAP)).pt_4().children(hole))
            .child(controls)
            .child(
                button("groups", "Hand groups")
                    .on_click(cx.listener(|this, _, _, cx| this.go(Screen::Groups, cx))),
            )
            .into_any_element()
    }
}
