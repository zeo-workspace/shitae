//! The "Shitae app" of the M5.1 spike, as a library: its view draws components it does not
//! know, through a registry of plain function pointers the launcher hands it at start. This
//! crate never changes during the spike, so its code is never in a patch.
//!
//! `SPIKE_CALL=direct` calls the pointer as stored; `SPIKE_CALL=hot` routes the call through
//! Subsecond's jump table, the way GPUI routes a view's render.

use gpui::{
    AnyElement, App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};
use gpui_platform::application;

/// A component the launcher registered: its name and the function that draws it.
pub type Component = (&'static str, fn() -> AnyElement);

struct HostCard {
    components: Vec<Component>,
    hot: bool,
}

impl Render for HostCard {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.components.iter().map(|(_, draw)| {
            if self.hot {
                subsecond::HotFn::current(*draw).call(())
            } else {
                draw()
            }
        });
        div().size_full().bg(rgb(0x1d2026)).p_8().child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .w(px(440.))
                .rounded_lg()
                .border_1()
                .border_color(rgb(0x464b57))
                .bg(rgb(0x2f343e))
                .text_color(rgb(0xdce0e5))
                .child(div().text_lg().child("Which database should the tests use?"))
                .children(rows),
        )
    }
}

pub fn run(components: Vec<Component>) {
    let hot = std::env::var("SPIKE_CALL").as_deref() == Ok("hot");
    eprintln!(r#"{{"event":"start","call":"{}"}}"#, if hot { "hot" } else { "direct" });
    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(520.), px(240.)), cx);
        let opening = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| cx.new(|_| HostCard { components, hot }),
        );
        // No logger is installed in the spike, so a failure is reported here, not via `log`.
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                eprintln!(
                    r#"{{"event":"open_window_failed","error":{:?}}}"#,
                    format!("{error:#}")
                );
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}
