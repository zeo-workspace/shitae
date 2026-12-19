//! States mode (mockup 02): every fixture of the document drawn side by side, from the
//! editor's current document, so an unsaved edit shows in every state at once.

use gpui::{
    InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px, rgb,
};
use shitae_doc::Document;
use shitae_doc::style::{Size, StyleOp};
use shitae_render::{DesignHooks, render_document_with};

use crate::editor::Editor;
use crate::widgets::{CANVAS, MUTED, WARN};

/// A cell for a view that does not fix its own width.
const CELL_WIDTH: f32 = 440.;

/// Wide enough for a root with a fixed width, so a wide view does not run over its neighbor.
fn cell_width(document: &Document) -> f32 {
    document
        .root
        .style
        .iter()
        .filter_map(|op| match op {
            StyleOp::W(Size::Px(width)) => Some(*width),
            _ => None,
        })
        .fold(CELL_WIDTH, f32::max)
}

pub fn states_view(editor: &Editor) -> impl IntoElement {
    let mut cells = Vec::new();
    let mut problems = Vec::new();
    // No selection or drag here; only the components, so Rust parts draw in every state.
    let hooks = DesignHooks {
        components: editor.components.clone(),
        ..DesignHooks::default()
    };
    if let (Some(document), Some(fixtures)) = (&editor.document, &editor.fixtures) {
        for (index, fixture) in fixtures.fixtures.iter().enumerate() {
            let view = render_document_with(
                document,
                fixture.bound_props(&document.props),
                &editor.theme,
                &hooks,
            );
            problems.extend(
                view.problems
                    .iter()
                    .map(|problem| format!("{}: {problem}", fixture.name)),
            );
            cells.push(
                div()
                    // The states draw the same nodes: each keeps its own hover and scroll.
                    .id(("state", index))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child(SharedString::from(fixture.name.clone())),
                    )
                    .child(div().w(px(cell_width(document))).child(view.element)),
            );
        }
    }
    div()
        .id("states")
        .flex_1()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .bg(rgb(CANVAS))
        .children(problems.into_iter().map(|problem| {
            div()
                .px_3()
                .py_1()
                .text_xs()
                .text_color(rgb(WARN))
                .child(SharedString::from(problem))
        }))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(px(28.))
                .p(px(24.))
                .children(cells),
        )
}
