//! What the designer drags: a node already in the document, or a new one from the palette.
//! Lives here because the canvas (this crate) and the layers tree (the app) take the same
//! drops.

use gpui::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px, rgb,
};
use shitae_doc::Kind;

#[derive(Clone, Debug)]
pub enum DragPayload {
    /// The node with this id, to be moved.
    Node(String),
    /// A new node of this kind, to be inserted; the label names it in the preview.
    Insert { label: String, kind: Kind },
}

/// The small tag that follows the pointer during a drag.
pub struct DragPreview {
    label: SharedString,
}

impl DragPreview {
    pub fn of(payload: &DragPayload) -> Self {
        let label = match payload {
            DragPayload::Node(id) => format!("move {id}"),
            DragPayload::Insert { label, .. } => format!("insert {label}"),
        };
        DragPreview {
            label: label.into(),
        }
    }
}

impl Render for DragPreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(6.))
            .py(px(2.))
            .rounded(px(4.))
            .bg(rgb(0x27324a))
            .border_1()
            .border_color(rgb(0x6b9bf2))
            .text_xs()
            .text_color(rgb(0xd5d8dd))
            .child(self.label.clone())
    }
}
