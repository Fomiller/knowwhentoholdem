use std::borrow::Cow;

use gpui::{
    App, ClickEvent, Context, FontWeight, Hsla, SharedString, Window, WindowOptions, div,
    prelude::*, px, rgb,
};
use wasm_bindgen::prelude::*;

const FONTS: [&[u8]; 2] = [
    include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf"),
    include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf"),
];

const ANSWERS: [&str; 4] = ["Premium", "Strong", "Playable", "Fold"];

struct Card {
    rank: &'static str,
    suit: &'static str,
    red: bool,
}

struct Spike {
    cards: [Card; 2],
    last: SharedString,
    taps: usize,
}

impl Spike {
    fn answer(&mut self, label: &'static str, cx: &mut Context<Self>) {
        self.taps += 1;
        self.last = format!("{label} ({} taps)", self.taps).into();
        web_sys::console::log_1(&format!("answer: {label}").into());
        cx.notify();
    }
}

fn card(card: &Card) -> impl IntoElement {
    let color: Hsla = if card.red {
        rgb(0xc62828).into()
    } else {
        rgb(0x111111).into()
    };
    div()
        .w(px(84.))
        .h(px(120.))
        .rounded_lg()
        .bg(rgb(0xfafafa))
        .border_1()
        .border_color(rgb(0x9e9e9e))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .text_color(color)
        .font_weight(FontWeight::SEMIBOLD)
        .child(div().text_3xl().child(card.rank))
        .child(div().text_3xl().child(card.suit))
}

impl Render for Spike {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = ANSWERS.iter().enumerate().map(|(i, label)| {
            let label: &'static str = label;
            div()
                .id(i)
                .min_h(px(48.))
                .px_4()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .bg(rgb(0x1e3a5f))
                .text_color(rgb(0xffffff))
                .text_lg()
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0x2b5288)))
                .active(|style| style.bg(rgb(0x14263f)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.answer(label, cx)))
                .child(label)
        });

        div()
            .size_full()
            .bg(rgb(0x0f5132))
            .text_color(rgb(0xffffff))
            .font_family("IBM Plex Sans")
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p_4()
            .child(div().text_xl().child("knowwhentoholdem"))
            .child(div().flex().gap_3().children(self.cards.iter().map(card)))
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_3()
                    .w_full()
                    .max_w(px(420.))
                    .children(buttons),
            )
            .child(div().min_h(px(28.)).child(self.last.clone()))
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(|cx: &mut App| {
        let fonts = FONTS.iter().map(|bytes| Cow::Borrowed(*bytes)).collect();
        if let Err(error) = cx.text_system().add_fonts(fonts) {
            web_sys::console::error_1(&format!("failed to load fonts: {error:#}").into());
            return;
        }
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| Spike {
                cards: [
                    Card {
                        rank: "K",
                        suit: "\u{2665}",
                        red: true,
                    },
                    Card {
                        rank: "J",
                        suit: "\u{2665}",
                        red: true,
                    },
                ],
                last: "Tap an answer".into(),
                taps: 0,
            })
        })
        .expect("open window");
    });
}
