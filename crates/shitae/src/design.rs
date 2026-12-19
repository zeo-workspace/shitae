//! Design mode (mockup 01): the layers tree with the insert palette on the left, the canvas
//! in the middle. Clicking a layer or a node on the canvas selects it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext, Context, Div, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use shitae_doc::{Content, Kind, Node};
use shitae_render::{DesignHooks, DragPayload, DragPreview, render_document_with};

use crate::editor::Editor;
use crate::placement::DropAt;
use crate::widgets::{BOUND, CANVAS, FAINT, INK, LINE, MUTED, PANEL, PENCIL, PENCIL_SOFT, WARN};
use crate::widgets::{EditorHandler, button, section};

/// The short tag a layer row shows after its name.
fn kind_tag(kind: &Kind) -> &'static str {
    match kind {
        Kind::Div => "div",
        Kind::Row => "h_flex",
        Kind::Column => "v_flex",
        Kind::Text(_) => "Label",
        Kind::Component { .. } => "Rust",
    }
}

/// A layer row: the row takes drops (inside a container, after anything else), and a thin
/// strip above it takes drops that go right before it.
fn layer_rows(
    node: &Node,
    depth: usize,
    editor: &Editor,
    rows: &mut Vec<AnyElement>,
    cx: &mut Context<Editor>,
) {
    let selected = editor.selected.as_deref() == Some(node.id.as_str());
    let indent = 12. + 14. * depth as f32;
    let id = node.id.clone();
    let (gap_target, row_target) = (node.id.clone(), node.id.clone());
    let gap = div()
        .id(SharedString::from(format!("gap-{}", node.id)))
        .h(px(4.))
        .ml(px(indent))
        .drag_over::<DragPayload>(|style, _, _, _| style.bg(rgb(PENCIL)))
        .on_drop(cx.listener(move |editor, payload: &DragPayload, _, cx| {
            editor.drop_payload(payload, &gap_target, DropAt::Before, cx);
        }));
    let mut row = div()
        .id(SharedString::from(format!("layer-{}", node.id)))
        .flex()
        .flex_row()
        .gap(px(6.))
        .pl(px(indent))
        .pr(px(8.))
        .py(px(1.))
        .text_xs()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0x2a2f37)))
        .drag_over::<DragPayload>(|style, _, _, _| style.bg(rgb(PENCIL_SOFT)))
        .on_drop(cx.listener(move |editor, payload: &DragPayload, _, cx| {
            editor.drop_payload(payload, &row_target, DropAt::Onto, cx);
        }))
        .on_click(cx.listener(move |editor, _, _, cx| {
            editor.select(Some(id.clone()), cx);
        }))
        .on_drag(DragPayload::Node(node.id.clone()), |payload, _, _, cx| {
            cx.new(|_| DragPreview::of(payload))
        })
        .child(div().text_color(rgb(INK)).child(node.name.clone()))
        .child(div().text_color(rgb(FAINT)).child(kind_tag(&node.kind)));
    if let Kind::Text(Content::Bind(source)) = &node.kind {
        row = row.child(div().text_color(rgb(BOUND)).child(source.clone()));
    }
    if node.repeat.is_some() {
        row = row.child(div().text_color(rgb(BOUND)).child("for each"));
    }
    if node.when.is_some() {
        row = row.child(div().text_color(rgb(BOUND)).child("when"));
    }
    if selected {
        row = row.bg(rgb(PENCIL_SOFT)).text_color(rgb(PENCIL));
    }
    rows.push(gap.into_any_element());
    rows.push(row.into_any_element());
    for child in &node.children {
        layer_rows(child, depth + 1, editor, rows, cx);
    }
    // A strip closing the children, at the child indent: drops there go after the last
    // child, which no other zone can say (the last child itself may be a container).
    if let Some(last) = node.children.last() {
        let target = last.id.clone();
        rows.push(
            div()
                .id(SharedString::from(format!("after-{}", last.id)))
                .h(px(6.))
                .ml(px(indent + 14.))
                .drag_over::<DragPayload>(|style, _, _, _| style.bg(rgb(PENCIL)))
                .on_drop(cx.listener(move |editor, payload: &DragPayload, _, cx| {
                    editor.drop_payload(payload, &target, DropAt::After, cx);
                }))
                .into_any_element(),
        );
    }
}

/// What the palette offers: a label and the kind of node it inserts.
fn palette_items() -> [(&'static str, Kind); 4] {
    [
        ("Row", Kind::Row),
        ("Column", Kind::Column),
        ("Block", Kind::Div),
        ("Text", Kind::Text(Content::Literal("Text".to_owned()))),
    ]
}

/// Each item inserts at the selection when clicked, or wherever it is dropped when dragged.
fn insert_palette(editor: &Editor, cx: &mut Context<Editor>) -> Div {
    let target = editor
        .selected
        .clone()
        .or_else(|| editor.document.as_ref().map(|doc| doc.root.id.clone()));
    let items: Vec<AnyElement> = palette_items()
        .into_iter()
        .map(|(label, kind)| {
            let payload = DragPayload::Insert {
                label: label.to_owned(),
                kind,
            };
            let clicked = payload.clone();
            let target = target.clone();
            div()
                .id(SharedString::from(format!("insert-{label}")))
                .px(px(8.))
                .py(px(2.))
                .rounded(px(4.))
                .text_xs()
                .border_1()
                .border_color(rgb(LINE))
                .text_color(rgb(INK))
                .cursor_grab()
                .hover(|style| style.bg(rgb(0x2a2f37)))
                .on_click(cx.listener(move |editor, _, _, cx| {
                    if let Some(target) = &target {
                        editor.drop_payload(&clicked, target, DropAt::Onto, cx);
                    }
                }))
                .on_drag(payload, |payload, _, _, cx| {
                    cx.new(|_| DragPreview::of(payload))
                })
                .child(label)
                .into_any_element()
        })
        .collect();
    section("Insert")
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(4.))
                .children(items),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(FAINT))
                .child("Click: inside the selected container, or after the selection. Or drag it onto a layer or the canvas."),
        )
}

pub fn layers_panel(editor: &Editor, cx: &mut Context<Editor>) -> Div {
    let mut rows = Vec::new();
    if let Some(document) = &editor.document {
        layer_rows(&document.root, 0, editor, &mut rows, cx);
    }
    div()
        .w(px(260.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .bg(rgb(PANEL))
        .border_r_1()
        .border_color(rgb(LINE))
        .child(section("Layers").child(div().flex().flex_col().children(rows)))
        .child(insert_palette(editor, cx))
}

fn fixture_picker(editor: &Editor, cx: &mut Context<Editor>) -> Div {
    let names: Vec<String> = editor
        .fixtures
        .as_ref()
        .map(|set| {
            set.fixtures
                .iter()
                .map(|fixture| fixture.name.clone())
                .collect()
        })
        .unwrap_or_default();
    let buttons: Vec<AnyElement> = names
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            let handler = Box::new(
                move |editor: &mut Editor, _: &mut Window, cx: &mut Context<Editor>| {
                    editor.fixture_index = index;
                    cx.notify();
                },
            ) as EditorHandler;
            button(
                format!("fixture-{index}"),
                name,
                editor.fixture_index == index,
                Some(handler),
                cx,
            )
            .into_any_element()
        })
        .collect();
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.))
        .px(px(16.))
        .py(px(8.))
        .border_b_1()
        .border_color(rgb(LINE))
        .child(div().text_xs().text_color(rgb(MUTED)).child("Fixture"))
        .children(buttons)
}

/// The canvas of Design and Bindings modes; `show_bindings` outlines bound nodes in violet.
pub fn canvas(editor: &Editor, show_bindings: bool, cx: &mut Context<Editor>) -> Div {
    let weak = cx.entity().downgrade();
    let on_select = Rc::new(move |id: &str, _: &mut Window, cx: &mut App| {
        let id = id.to_owned();
        // The editor is gone only while its window closes; nothing to select then.
        let _ = weak.update(cx, |editor, cx| editor.select(Some(id), cx));
    });
    let weak = cx.entity().downgrade();
    let on_drop = Rc::new(
        move |payload: &DragPayload, target: &str, _: &mut Window, cx: &mut App| {
            let _ = weak.update(cx, |editor, cx| {
                editor.drop_payload(payload, target, DropAt::Onto, cx)
            });
        },
    );
    let weak = cx.entity().downgrade();
    let on_drag_hover = Rc::new(
        move |id: &str, area: f32, at: (f32, f32), _: &mut Window, cx: &mut App| {
            let _ = weak.update(cx, |editor, cx| editor.drag_hover(id, area, at, cx));
        },
    );
    let hooks = DesignHooks {
        selected: editor.selected.clone(),
        on_select: Some(on_select),
        on_drop: Some(on_drop),
        show_bindings,
        on_drag_hover: Some(on_drag_hover),
        drop_hover: editor.drop_hover.as_ref().map(|(id, _, _)| id.clone()),
        components: editor.components.clone(),
        scroll: editor.canvas_scroll.clone(),
    };
    // `items_start` lets the drawing take its own width, so the selection outline fits it.
    let mut body = div().flex().flex_col().items_start().gap(px(8.)).p(px(32.));
    if let (Some(document), Some((_, props))) = (&editor.document, editor.canvas_props()) {
        let view = render_document_with(document, props, &editor.theme, &hooks);
        body = body.child(view.element).children(
            view.problems
                .into_iter()
                .map(|problem| div().text_xs().text_color(rgb(WARN)).child(problem)),
        );
    }
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .bg(rgb(CANVAS))
        .child(fixture_picker(editor, cx))
        .child(body)
        .child(
            div()
                .px(px(32.))
                .text_xs()
                .text_color(rgb(FAINT))
                .child("Click to select; drag onto a container to move inside it, onto anything else to move after it. ctrl+s saves, ctrl+z undoes."),
        )
}
