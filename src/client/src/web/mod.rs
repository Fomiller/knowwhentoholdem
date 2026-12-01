mod cards;
mod groups;
mod read;
mod start;
mod stats_view;
mod theme;

use std::borrow::Cow;

use gpui::{
    AnyElement, App, Context, FocusHandle, KeyDownEvent, Window, WindowOptions, div, prelude::*,
    px, rgb,
};
use rand::SeedableRng;
use rand::rngs::SmallRng;
use wasm_bindgen::prelude::*;

use crate::drill::{ReadDrill, StartDrill};
use cards::button;
use theme::*;

const FONTS: [&[u8]; 2] = [
    include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf"),
    include_bytes!("../../assets/fonts/IBMPlexSans-SemiBold.ttf"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Read,
    Start,
    Groups,
    Stats,
}

struct Root {
    screen: Screen,
    read: ReadDrill,
    start: StartDrill,
    rng: SmallRng,
    focus: FocusHandle,
}

fn now() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or_else(js_sys::Date::now)
}

fn seed() -> u64 {
    let random = (js_sys::Math::random() * (1u64 << 53) as f64) as u64;
    random ^ (js_sys::Date::now() as u64).rotate_left(32)
}

impl Root {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut rng = SmallRng::seed_from_u64(seed());
        Root {
            screen: Screen::Home,
            read: ReadDrill::new(&mut rng),
            start: StartDrill::new(&mut rng),
            rng,
            focus: cx.focus_handle(),
        }
    }

    fn go(&mut self, screen: Screen, cx: &mut Context<Self>) {
        self.read.pause();
        self.start.pause();
        self.screen = screen;
        cx.notify();
    }

    fn key(&mut self, key: &str, cx: &mut Context<Self>) {
        match key {
            "space" | "enter" => match self.screen {
                Screen::Read => self.read.advance(&mut self.rng),
                Screen::Start => self.start.advance(&mut self.rng),
                _ => return,
            },
            _ => {
                let Some(n) = key.parse::<usize>().ok().filter(|n| *n >= 1) else {
                    return;
                };
                match self.screen {
                    Screen::Read => self.read_answer(n - 1),
                    Screen::Start => self.start_answer(n - 1),
                    _ => return,
                }
            }
        }
        cx.notify();
    }

    fn top_bar(&self, title: &str, streak: Option<u32>, cx: &mut Context<Self>) -> AnyElement {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                button("home", "Home")
                    .on_click(cx.listener(|this, _, _, cx| this.go(Screen::Home, cx))),
            )
            .child(div().text_lg().child(title.to_owned()))
            .child(
                div()
                    .min_w(px(72.))
                    .text_color(rgb(MUTED))
                    .child(streak.map(|s| format!("Streak {s}")).unwrap_or_default()),
            )
            .into_any_element()
    }

    fn home(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .w_full()
            .max_w(px(420.))
            .child(div().text_3xl().child("knowwhentoholdem"))
            .child(div().text_color(rgb(MUTED)).child("Read your hand fast."))
            .child(
                button("go-read", "Read your hand")
                    .w_full()
                    .text_lg()
                    .on_click(cx.listener(|this, _, _, cx| this.go(Screen::Read, cx))),
            )
            .child(
                button("go-start", "Starting hands")
                    .w_full()
                    .text_lg()
                    .on_click(cx.listener(|this, _, _, cx| this.go(Screen::Start, cx))),
            )
            .child(
                button("go-stats", "Stats")
                    .w_full()
                    .text_lg()
                    .on_click(cx.listener(|this, _, _, cx| this.go(Screen::Stats, cx))),
            )
            .into_any_element()
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width.as_f32();
        let body = match self.screen {
            Screen::Home => self.home(cx),
            Screen::Read => {
                self.read.shown(now());
                self.read_view(width, cx)
            }
            Screen::Start => {
                self.start.shown(now());
                self.start_view(width, cx)
            }
            Screen::Groups => self.groups_view(width, cx),
            Screen::Stats => self.stats_view(cx),
        };
        div()
            .id("root")
            .track_focus(&self.focus)
            .on_key_down(
                cx.listener(|this, event: &KeyDownEvent, _, cx| this.key(&event.keystroke.key, cx)),
            )
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(FELT))
            .text_color(rgb(TEXT))
            .font_family("IBM Plex Sans")
            .flex()
            .flex_col()
            .items_center()
            .p(px(PAD))
            .pt(px(PAD * 2.))
            .child(body)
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
        cx.open_window(WindowOptions::default(), |window, cx| {
            let root = cx.new(Root::new);
            let focus = root.read(cx).focus.clone();
            window.focus(&focus, cx);
            root
        })
        .expect("open window");
    });
}
