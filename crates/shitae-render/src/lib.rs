//! Draws a Shitae document with GPUI at runtime (the canvas and the States gallery).

pub mod apply;
pub mod components;
pub mod drag;
pub mod render;
pub mod theme;

pub use components::{ComponentArgument, ComponentFn, ComponentRegistry, take_argument};
pub use drag::{DragPayload, DragPreview};
pub use render::{
    DesignHooks, DragHoverHandler, DropHandler, RenderedView, SelectHandler, render_document,
    render_document_with,
};
pub use theme::ShitaeTheme;
