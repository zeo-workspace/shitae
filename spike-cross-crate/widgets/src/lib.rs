//! The "project crate" of the M5.1 spike: a component the app only calls. Its body is what
//! the spike edits, so a log line from inside it proves which version the window drew.

use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{IntoElement, ParentElement, Styled, div, rgb};

/// Edited during the spike.
const ROW_LABEL: &str = "Postgres in a container";

/// One option row, like the question card's `OptionRow`.
pub fn option_row() -> impl IntoElement {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    eprintln!(r#"{{"event":"row_render","ts_ms":{now_ms},"label":{ROW_LABEL:?}}}"#);
    div()
        .flex()
        .gap_2()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(0x3b414d))
        .child(div().size_3().rounded_full().bg(rgb(0x74ade8)))
        .child(ROW_LABEL)
}
