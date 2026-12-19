//! M0 spike. Every render logs one JSON line carrying `LABEL`, so the time from saving an
//! edit to the window drawing it can be read from the log instead of judged by eye.

use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

/// Edited during the spike; the log line proves which version the window drew.
const LABEL: &str = "Which database should the integration tests use?";

struct SpikeCard;

impl Render for SpikeCard {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        eprintln!(r#"{{"event":"render","ts_ms":{now_ms},"label":{LABEL:?}}}"#);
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
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(0xa9afbc))
                        .child("Claude is asking"),
                )
                .child(div().text_lg().child(LABEL)),
        )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(520.), px(240.)), cx);
        let opening = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| SpikeCard),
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
