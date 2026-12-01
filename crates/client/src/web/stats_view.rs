use std::hash::Hash;

use gpui::{AnyElement, Context, Div, div, prelude::*, px, rgb};
use poker_core::{Category, Tier};

use super::Root;
use super::theme::*;
use crate::stats::Stats;

fn seconds(ms: Option<f64>) -> String {
    ms.map(|ms| format!("{:.1}s", ms / 1000.))
        .unwrap_or_else(|| "-".into())
}

fn percent(x: Option<f64>) -> String {
    x.map(|x| format!("{:.0}%", x * 100.))
        .unwrap_or_else(|| "-".into())
}

fn row(cells: Vec<String>) -> Div {
    div()
        .flex()
        .justify_between()
        .gap_2()
        .w_full()
        .children(cells.into_iter().map(|c| div().child(c)))
}

fn section<A: Copy + Eq + Hash>(
    title: &str,
    stats: &Stats<A>,
    label: fn(A) -> &'static str,
) -> Div {
    let mut section = div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .child(div().text_xl().child(title.to_owned()))
        .child(div().text_color(rgb(MUTED)).child(format!(
            "Answers {}   Accuracy {}   Median {}   Best streak {}",
            stats.total(),
            percent(stats.accuracy()),
            seconds(stats.median_ms()),
            stats.best_streak()
        )));
    if stats.total() == 0 {
        return section.child(div().text_color(rgb(MUTED)).child("No answers yet."));
    }

    let mistakes = stats.top_mistakes(5);
    if !mistakes.is_empty() {
        section = section
            .child(div().pt_2().child("Most common mistakes"))
            .children(mistakes.into_iter().map(|(picked, correct, n)| {
                row(vec![
                    format!("Picked {} when it was {}", label(picked), label(correct)),
                    format!("{n}x"),
                ])
            }));
    }

    section
        .child(div().pt_2().child("By right answer"))
        .child(
            row(vec![
                "Answer".into(),
                "Count".into(),
                "Right".into(),
                "Median".into(),
            ])
            .text_color(rgb(MUTED)),
        )
        .children(
            stats
                .by_correct()
                .into_iter()
                .map(|(correct, n, acc, med)| {
                    row(vec![
                        label(correct).to_owned(),
                        format!("{n}"),
                        percent(Some(acc)),
                        seconds(Some(med)),
                    ])
                }),
        )
}

impl Root {
    pub(super) fn stats_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_6()
            .w_full()
            .max_w(px(560.))
            .child(self.top_bar("Stats", None, cx))
            .child(div().text_color(rgb(MUTED)).child("This visit only."))
            .child(section("Read your hand", &self.read.stats, Category::label))
            .child(section("Starting hands", &self.start.stats, Tier::label))
            .into_any_element()
    }
}
