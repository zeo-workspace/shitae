//! The "launcher" of the M5.1 spike, shaped like the one `shitae launch` will write: it owns
//! no view, only registers the project's components with the host and runs it.
//! (Run 1 of the spike had the view here instead; see evidence-1-view-in-tip/.)

use gpui::{AnyElement, IntoElement};

fn option_row() -> AnyElement {
    spike_widgets::option_row().into_any_element()
}

fn main() {
    spike_host::run(vec![("OptionRow", option_row)]);
}
