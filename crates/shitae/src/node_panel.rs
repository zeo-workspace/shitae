//! The right column (mockup 01): the selected node's name and text, its repeat, the
//! structure buttons, then the style sections from `inspector.rs`.

use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, rgb,
};
use shitae_doc::edit::parent_of;
use shitae_doc::typed_text::switched;
use shitae_doc::{
    BindingRole, Content, Document, EditCommand, Kind, Node, PropType, Repeat, Variant,
    binding_candidates,
};

use crate::editor::{Editor, TextTarget};
use crate::inspector::style_sections;
use crate::pickers::StyleTarget;
use crate::widgets::{
    BOUND, EditorHandler, FAINT, GRAPHITE, INK, LINE, MUTED, PANEL, PENCIL, button, command_button,
    field, section, stepper,
};

/// A value that turns into a one-line editor when clicked; Enter applies, Escape cancels.
fn text_value(
    editor: &Editor,
    target: TextTarget,
    current: &str,
    color: u32,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let editing = editor.editing.as_ref().filter(|edit| edit.target == target);
    let shown = match editing {
        Some(edit) => format!("{}▏", edit.buffer),
        None => current.to_owned(),
    };
    let initial = current.to_owned();
    let id = SharedString::from(format!("edit-{target:?}"));
    div()
        .id(id)
        .min_w(px(160.))
        .px(px(6.))
        .py(px(2.))
        .rounded(px(4.))
        .bg(rgb(GRAPHITE))
        .border_1()
        .border_color(rgb(if editing.is_some() { PENCIL } else { LINE }))
        .text_xs()
        .text_color(rgb(color))
        .cursor_text()
        .on_click(cx.listener(move |editor, _, window, cx| {
            editor.begin_text_edit(target.clone(), initial.clone(), window, cx);
        }))
        .child(shown)
        .into_any_element()
}

fn node_section(editor: &Editor, node: &Node, cx: &mut Context<Editor>) -> Div {
    let mut section = section(format!("{} · {}", node.name, node.id)).child(field(
        "Name",
        vec![text_value(
            editor,
            TextTarget::Name(node.id.clone()),
            &node.name,
            INK,
            cx,
        )],
    ));
    if let Kind::Text(content) = &node.kind {
        let (source, bound) = match content {
            Content::Literal(text) => (text.clone(), false),
            Content::Bind(source) => (source.clone(), true),
        };
        let toggle = switched(content).map(|content| EditCommand::SetKind {
            node: node.id.clone(),
            kind: Kind::Text(content),
        });
        section = section.child(field(
            if bound { "Bound to" } else { "Text" },
            vec![
                text_value(
                    editor,
                    TextTarget::Text(node.id.clone()),
                    &source,
                    if bound { BOUND } else { INK },
                    cx,
                ),
                command_button("text-bind", "bind", bound, toggle, cx).into_any_element(),
            ],
        ));
    }
    if let Some(when) = &node.when {
        section = section.child(field(
            "Shown when",
            vec![
                div()
                    .text_xs()
                    .text_color(rgb(BOUND))
                    .child(when.clone())
                    .into_any_element(),
            ],
        ));
    }
    section
}

/// Every list-typed prop, as the expression a repeat iterates: `props.options`.
fn list_sources(document: &Document) -> Vec<String> {
    document
        .props
        .iter()
        .filter(|prop| matches!(prop.ty, PropType::List(_)))
        .map(|prop| format!("props.{}", prop.name))
        .collect()
}

fn repeat_section(editor: &Editor, node: &Node, cx: &mut Context<Editor>) -> Option<Div> {
    let document = editor.document.as_ref()?;
    parent_of(document, &node.id)?;
    let sources = list_sources(document);
    let position = node
        .repeat
        .as_ref()
        .and_then(|repeat| sources.iter().position(|source| *source == repeat.over));
    let with_source = |over: &String| {
        let (item, index) = match &node.repeat {
            Some(repeat) => (repeat.item.clone(), repeat.index.clone()),
            None => ("item".to_owned(), Some("index".to_owned())),
        };
        Some(EditCommand::SetRepeat {
            node: node.id.clone(),
            repeat: Some(Repeat {
                over: over.clone(),
                item,
                index,
            }),
        })
    };
    let previous = position
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| sources.get(i))
        .and_then(with_source);
    let next = match position {
        Some(i) => sources.get(i + 1),
        None => sources.first(),
    }
    .and_then(with_source);
    let clear = node.repeat.as_ref().map(|_| EditCommand::SetRepeat {
        node: node.id.clone(),
        repeat: None,
    });
    let shown = node
        .repeat
        .as_ref()
        .map_or("once".to_owned(), |repeat| repeat.over.clone());
    let mut section = section("Repeat").child(field(
        "For each",
        stepper("repeat", shown, previous, next, clear, cx),
    ));
    if let Some(repeat) = &node.repeat {
        let names = match &repeat.index {
            Some(index) => format!("{} · {index}", repeat.item),
            None => repeat.item.clone(),
        };
        section = section.child(field(
            "Names",
            vec![
                div()
                    .text_xs()
                    .text_color(rgb(BOUND))
                    .child(names)
                    .into_any_element(),
            ],
        ));
    }
    Some(section)
}

fn structure_section(editor: &Editor, node: &Node, cx: &mut Context<Editor>) -> Option<Div> {
    let document = editor.document.as_ref()?;
    let (parent, index) = parent_of(document, &node.id)?;
    let siblings = document
        .nodes()
        .into_iter()
        .find(|candidate| candidate.id == parent)
        .map_or(0, |parent| parent.children.len());
    let moved = |to: usize| EditCommand::Move {
        node: node.id.clone(),
        parent: parent.clone(),
        index: to,
    };
    let up = index.checked_sub(1).map(moved);
    let down = (index + 1 < siblings).then(|| moved(index + 1));
    let delete = EditCommand::Delete {
        node: node.id.clone(),
    };
    Some(section("Structure").child(field(
        "Order",
        vec![
            command_button("move-up", "Move up", false, up, cx).into_any_element(),
            command_button("move-down", "Move down", false, down, cx).into_any_element(),
            command_button("delete", "Delete", false, Some(delete), cx).into_any_element(),
        ],
    )))
}

/// The scroll region needs a bounded height, which a flex child only gets with `min_h_0`.
fn panel_frame() -> Div {
    div().flex().flex_shrink_0().h_full().min_h_0()
}

/// Which style the sections below edit: the base, the one under the pointer, or one variant, and
/// a button that adds a variant on the first condition in scope and switches to it.
fn style_target_section(editor: &Editor, node: &Node, cx: &mut Context<Editor>) -> Div {
    let current = editor.style_target_of(node);
    let pick = |target: StyleTarget| -> EditorHandler {
        Box::new(move |editor, _, cx| {
            editor.style_target = target;
            cx.notify();
        })
    };
    let mut targets = vec![
        button(
            "style-base",
            "base",
            current == StyleTarget::Base,
            Some(pick(StyleTarget::Base)),
            cx,
        )
        .into_any_element(),
    ];
    for (index, variant) in node.variants.iter().enumerate() {
        targets.push(
            button(
                format!("style-variant-{index}"),
                format!("while {}", variant.when),
                current == StyleTarget::Variant(index),
                Some(pick(StyleTarget::Variant(index))),
                cx,
            )
            .into_any_element(),
        );
    }
    let first_condition = editor.document.as_ref().and_then(|document| {
        binding_candidates(document, &node.id, BindingRole::Condition)
            .into_iter()
            .next()
    });
    let add = first_condition.map(|when| {
        let id = node.id.clone();
        let index = node.variants.len();
        Box::new(
            move |editor: &mut Editor, _: &mut gpui::Window, cx: &mut Context<Editor>| {
                let command = EditCommand::AddVariant {
                    node: id.clone(),
                    variant: Variant {
                        when: when.clone(),
                        style: Vec::new(),
                    },
                };
                if editor.run(command, cx) {
                    editor.style_target = StyleTarget::Variant(index);
                }
            },
        ) as EditorHandler
    });
    targets.push(button("style-add-variant", "+ variant", false, add, cx).into_any_element());
    // Not on the root: its caller owns the element id a hover needs.
    let root = editor.document.as_ref().map(|document| &document.root.id);
    if root != Some(&node.id) {
        let on = current == StyleTarget::Hover;
        targets.push(
            button(
                "style-hover",
                "mouse over",
                on,
                Some(pick(StyleTarget::Hover)),
                cx,
            )
            .into_any_element(),
        );
    }
    section("Style of")
        .child(field("Editing", targets))
        .child(
            div()
                .text_xs()
                .text_color(rgb(FAINT))
                .child("A variant's ops apply on top of the base while its condition holds; change the condition in Bindings."),
        )
}

pub fn node_panel(editor: &Editor, cx: &mut Context<Editor>) -> Div {
    let panel = div()
        .id("inspector")
        .w(px(380.))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .bg(rgb(PANEL))
        .border_l_1()
        .border_color(rgb(LINE));
    let selected = editor
        .document
        .as_ref()
        .zip(editor.selected.as_deref())
        .and_then(|(document, id)| {
            document
                .nodes()
                .into_iter()
                .find(|node| node.id == id)
                .cloned()
        });
    let Some(node) = selected else {
        return panel_frame().child(
            panel.child(
                div()
                    .p(px(12.))
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("Select a layer to edit it."),
            ),
        );
    };
    let mut sections = vec![node_section(editor, &node, cx)];
    sections.extend(repeat_section(editor, &node, cx));
    sections.extend(structure_section(editor, &node, cx));
    sections.push(style_target_section(editor, &node, cx));
    // The style sections read `style`: show them the chosen variant's ops instead.
    let mut styled = node.clone();
    match editor.style_target_of(&node) {
        StyleTarget::Base => {}
        StyleTarget::Variant(index) => styled.style = node.variants[index].style.clone(),
        StyleTarget::Hover => styled.style = node.hover.clone(),
    }
    sections.extend(style_sections(editor, &styled, cx));
    panel_frame().child(
        panel.children(sections).child(
            div()
                .p(px(12.))
                .text_xs()
                .text_color(rgb(FAINT))
                .child("Every control is one undoable edit."),
        ),
    )
}
