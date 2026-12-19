//! One answer option of the question card, written in Rust rather than as document nodes.
//! The document places it and binds its arguments; its look lives here.

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, rgb};

/// The tag a recommended option carries. The M5 proof edits this text while Shitae runs and
/// reads the redraw, so its render logs the tag it drew.
const RECOMMENDED_TAG: &str = "Recommended";

#[shitae_component::component]
pub fn option_row(label: SharedString, recommended: bool, selected: bool) -> impl IntoElement {
    if recommended {
        eprintln!(r#"{{"event":"option_row_render","tag":{RECOMMENDED_TAG:?}}}"#);
    }
    let radio = div()
        .size_3()
        .rounded_full()
        .border_1()
        .border_color(rgb(if selected { 0x74ade8 } else { 0x878a98 }));
    let radio = if selected {
        radio.bg(rgb(0x74ade8))
    } else {
        radio
    };
    let row = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .w_full()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(radio)
                .child(label),
        );
    if recommended {
        row.child(
            div()
                .text_xs()
                .text_color(rgb(0x878a98))
                .child(RECOMMENDED_TAG),
        )
    } else {
        row
    }
}
