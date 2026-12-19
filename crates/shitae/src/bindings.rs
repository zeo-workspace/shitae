//! Bindings mode (mockup 03): the props on the left (unused ones in grey), the canvas with
//! bound nodes outlined in violet, and on the right what the selected node reads — its
//! text, when it shows, what it repeats over, its variants' conditions. Every option offered
//! comes from `binding_candidates`, so it type-checks before it is clicked.

use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, rgb,
};
use shitae_doc::edit::parent_of;
use shitae_doc::{
    BindingRole, Content, Document, EditCommand, Kind, Node, PropDecl, PropType, Repeat,
    argument_role, binding_candidates, unused_props,
};

use crate::editor::{Editor, TextTarget};
use crate::widgets::{
    BOUND, FAINT, INK, LINE, MUTED, PANEL, WARN, command_button, field, section, stepper,
};

/// How a prop reads in Rust, as the generator prints it.
fn rust_type(prop: &PropDecl) -> String {
    match &prop.ty {
        PropType::Text => "SharedString".to_owned(),
        PropType::Bool => "bool".to_owned(),
        PropType::Int => "i64".to_owned(),
        PropType::Handler => "ClickHandler".to_owned(),
        PropType::List(_) => "Vec<…Item>".to_owned(),
        PropType::Record(_) => "struct".to_owned(),
    }
}

/// `prop_1`, `prop_2`…: a name the schema does not use yet, renamed in place afterwards.
fn fresh_prop_name(props: &[PropDecl]) -> String {
    (1..)
        .map(|n| format!("prop_{n}"))
        .find(|name| !props.iter().any(|prop| prop.name == *name))
        .unwrap_or_else(|| "prop_x".to_owned())
}

pub fn props_panel(editor: &Editor, cx: &mut Context<Editor>) -> Div {
    let mut panel = section("Props");
    if let Some(document) = &editor.document {
        let unused = unused_props(document);
        for prop in &document.props {
            let is_unused = unused.contains(&prop.name);
            let color = if is_unused { FAINT } else { BOUND };
            let target = TextTarget::Prop(prop.name.clone());
            let name = match editor.editing.as_ref().filter(|edit| edit.target == target) {
                Some(edit) => format!("{}▏", edit.buffer),
                None => prop.name.clone(),
            };
            let initial = prop.name.clone();
            // Only a prop nothing reads can be renamed or removed: anything else would break
            // an expression (the command would be refused anyway).
            let mut row = div()
                .id(SharedString::from(format!("prop-{}", prop.name)))
                .flex()
                .flex_row()
                .gap(px(6.))
                .items_center()
                .text_xs()
                .child(div().flex_1().text_color(rgb(color)).child(name))
                .child(div().text_color(rgb(FAINT)).child(rust_type(prop)));
            if is_unused {
                row = row
                    .cursor_text()
                    .on_click(cx.listener(move |editor, _, window, cx| {
                        editor.begin_text_edit(target.clone(), initial.clone(), window, cx);
                    }));
                let remove = EditCommand::RemoveProp {
                    name: prop.name.clone(),
                };
                row = row.child(command_button(
                    format!("prop-remove-{}", prop.name),
                    "×",
                    false,
                    Some(remove),
                    cx,
                ));
            }
            panel = panel.child(row);
        }
        let mut adders = Vec::new();
        for (label, ty) in [
            ("+ text", PropType::Text),
            ("+ bool", PropType::Bool),
            ("+ int", PropType::Int),
        ] {
            let add = EditCommand::AddProp {
                prop: PropDecl {
                    name: fresh_prop_name(&document.props),
                    ty,
                },
            };
            adders.push(
                command_button(format!("prop-add-{label}"), label, false, Some(add), cx)
                    .into_any_element(),
            );
        }
        panel = panel.child(field("New prop", adders));
    }
    div()
        .w(px(260.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .bg(rgb(PANEL))
        .border_r_1()
        .border_color(rgb(LINE))
        .child(panel.child(
            div()
                .text_xs()
                .text_color(rgb(FAINT))
                .child("The props struct is the contract with your code. A prop nothing reads is grey; click its name to rename it. Fixtures without a value draw it empty."),
        ))
}

/// One button per candidate; the current one is lit.
fn choices(
    prefix: &str,
    candidates: &[String],
    current: Option<&str>,
    make: impl Fn(&str) -> EditCommand,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    candidates
        .iter()
        .enumerate()
        .map(|(position, source)| {
            command_button(
                format!("{prefix}-{position}"),
                source.clone(),
                current == Some(source.as_str()),
                Some(make(source)),
                cx,
            )
            .into_any_element()
        })
        .collect()
}

fn text_section(node: &Node, candidates: &[String], cx: &mut Context<Editor>) -> Option<Div> {
    let Kind::Text(content) = &node.kind else {
        return None;
    };
    let id = node.id.clone();
    let (current, unbind) = match content {
        Content::Bind(source) => {
            // Unbinding keeps the text readable: the last path segment, e.g. `title`.
            let fallback = source.rsplit('.').next().unwrap_or(source).to_owned();
            let command = EditCommand::SetKind {
                node: id.clone(),
                kind: Kind::Text(Content::Literal(fallback)),
            };
            (Some(source.as_str()), Some(command))
        }
        Content::Literal(_) => (None, None),
    };
    let shown = match content {
        Content::Literal(text) => format!("\"{text}\""),
        Content::Bind(source) => source.clone(),
    };
    let mut controls = choices(
        "bind-text",
        candidates,
        current,
        |source| EditCommand::SetKind {
            node: id.clone(),
            kind: Kind::Text(Content::Bind(source.to_owned())),
        },
        cx,
    );
    controls.push(command_button("unbind-text", "Unbind", false, unbind, cx).into_any_element());
    Some(
        section("Text")
            .child(field(
                "Now",
                vec![
                    div()
                        .text_xs()
                        .text_color(rgb(BOUND))
                        .child(shown)
                        .into_any_element(),
                ],
            ))
            .child(field("Bind to", controls)),
    )
}

/// A component node's arguments. With a launcher, the component's own signature lists them
/// and each offers only expressions of its type; without one, the arguments the document
/// already sets are listed, since nothing else knows what the Rust function takes.
fn arguments_section(
    document: &Document,
    node: &Node,
    editor: &Editor,
    cx: &mut Context<Editor>,
) -> Option<Div> {
    let Kind::Component { name, props } = &node.kind else {
        return None;
    };
    let signature = editor.components.arguments(name);
    let mut rows: Vec<(String, Option<PropType>)> = match signature {
        Some(arguments) => arguments
            .iter()
            .map(|(argument, ty)| (argument.clone(), Some(ty.clone())))
            .collect(),
        None => Vec::new(),
    };
    for argument in props.keys() {
        if !rows.iter().any(|(known, _)| known == argument) {
            rows.push((argument.clone(), None));
        }
    }
    let set = |argument: &str, source: Option<&str>| {
        let mut next = props.clone();
        match source {
            Some(source) => next.insert(argument.to_owned(), source.to_owned()),
            None => next.remove(argument),
        };
        EditCommand::SetKind {
            node: node.id.clone(),
            kind: Kind::Component {
                name: name.clone(),
                props: next,
            },
        }
    };
    let mut panel = section(format!("Arguments of {name}"));
    if signature.is_none() {
        panel = panel.child(
            div()
                .text_xs()
                .text_color(rgb(MUTED))
                .child("No launcher links this component: its arguments are listed as the document sets them (shitae-launch shows its signature)."),
        );
    }
    for (argument, ty) in rows {
        let current = props.get(&argument).map(String::as_str);
        let (note, color) = match (current, &ty) {
            (Some(source), _) => (source.to_owned(), BOUND),
            (None, Some(_)) => ("not set".to_owned(), WARN),
            (None, None) => (String::new(), MUTED),
        };
        let note = if ty.is_none() && signature.is_some() {
            format!("{note} — not an argument of {name}")
        } else {
            note
        };
        let candidates = ty
            .as_ref()
            .and_then(argument_role)
            .map(|role| binding_candidates(document, &node.id, role))
            .unwrap_or_default();
        let mut controls = vec![
            div()
                .w_full()
                .text_xs()
                .text_color(rgb(color))
                .child(note)
                .into_any_element(),
        ];
        controls.extend(choices(
            &format!("arg-{argument}"),
            &candidates,
            current,
            |source| set(&argument, Some(source)),
            cx,
        ));
        let unset = current.map(|_| set(&argument, None));
        controls.push(
            command_button(format!("arg-{argument}-unset"), "Unset", false, unset, cx)
                .into_any_element(),
        );
        let label = match &ty {
            Some(ty) => format!("{argument}: {}", ty.describe()),
            None => argument.clone(),
        };
        panel = panel.child(field(label, controls));
    }
    Some(panel)
}

fn when_section(node: &Node, candidates: &[String], cx: &mut Context<Editor>) -> Div {
    let id = node.id.clone();
    let always = EditCommand::SetWhen {
        node: id.clone(),
        when: None,
    };
    let mut controls = vec![
        command_button(
            "when-always",
            "always",
            node.when.is_none(),
            Some(always),
            cx,
        )
        .into_any_element(),
    ];
    controls.extend(choices(
        "when",
        candidates,
        node.when.as_deref(),
        |source| EditCommand::SetWhen {
            node: id.clone(),
            when: Some(source.to_owned()),
        },
        cx,
    ));
    section("Shown when").child(field("Condition", controls))
}

fn repeat_section(node: &Node, candidates: &[String], cx: &mut Context<Editor>) -> Div {
    let id = node.id.clone();
    let (item, index) = match &node.repeat {
        Some(repeat) => (repeat.item.clone(), repeat.index.clone()),
        None => ("item".to_owned(), Some("index".to_owned())),
    };
    let once = EditCommand::SetRepeat {
        node: id.clone(),
        repeat: None,
    };
    let mut controls = vec![
        command_button("repeat-once", "once", node.repeat.is_none(), Some(once), cx)
            .into_any_element(),
    ];
    controls.extend(choices(
        "repeat",
        candidates,
        node.repeat.as_ref().map(|repeat| repeat.over.as_str()),
        |source| EditCommand::SetRepeat {
            node: id.clone(),
            repeat: Some(Repeat {
                over: source.to_owned(),
                item: item.clone(),
                index: index.clone(),
            }),
        },
        cx,
    ));
    section("For each").child(field("List", controls))
}

fn variants_section(node: &Node, candidates: &[String], cx: &mut Context<Editor>) -> Option<Div> {
    if node.variants.is_empty() {
        return None;
    }
    let mut section = section("Variants");
    for (index, variant) in node.variants.iter().enumerate() {
        let position = candidates.iter().position(|source| *source == variant.when);
        let pick = |at: Option<usize>| {
            at.and_then(|at| candidates.get(at))
                .map(|source| EditCommand::SetVariantWhen {
                    node: node.id.clone(),
                    index,
                    when: source.clone(),
                })
        };
        let previous = pick(position.and_then(|at| at.checked_sub(1)));
        let next = pick(Some(position.map_or(0, |at| at + 1)));
        let mut controls = stepper(
            &format!("variant-{index}"),
            variant.when.clone(),
            previous,
            next,
            None,
            cx,
        );
        let remove = EditCommand::RemoveVariant {
            node: node.id.clone(),
            index,
        };
        controls.push(
            command_button(
                format!("variant-{index}-remove"),
                "Remove",
                false,
                Some(remove),
                cx,
            )
            .into_any_element(),
        );
        let ops: Vec<String> = variant.style.iter().map(|op| format!("{op:?}")).collect();
        section = section.child(field("While", controls)).child(
            div()
                .pl(px(84.))
                .text_xs()
                .text_color(rgb(FAINT))
                .child(ops.join(", ")),
        );
    }
    Some(section)
}

pub fn bindings_panel(editor: &Editor, cx: &mut Context<Editor>) -> Div {
    let frame = div()
        .id("bindings")
        .overflow_y_scroll()
        .w(px(420.))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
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
    let (Some(document), Some(node)) = (&editor.document, selected) else {
        return scroll_frame().child(
            frame.child(
                div()
                    .p(px(12.))
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("Select a node to see what it reads."),
            ),
        );
    };
    let text = binding_candidates(document, &node.id, BindingRole::Text);
    let conditions = binding_candidates(document, &node.id, BindingRole::Condition);
    let mut sections = vec![section(format!("{} · {}", node.name, node.id))];
    sections.extend(text_section(&node, &text, cx));
    sections.extend(arguments_section(document, &node, editor, cx));
    sections.push(when_section(&node, &conditions, cx));
    if parent_of(document, &node.id).is_some() {
        // The repeat's own names are not in scope for what it walks over: ask its parent.
        let lists = parent_of(document, &node.id)
            .map(|(parent, _)| binding_candidates(document, &parent, BindingRole::List))
            .unwrap_or_default();
        sections.push(repeat_section(&node, &lists, cx));
    }
    sections.extend(variants_section(&node, &conditions, cx));
    scroll_frame().child(frame.children(sections).child(
        div()
            .p(px(12.))
            .text_xs()
            .text_color(rgb(INK))
            .child("Only expressions that type-check here are offered. Anything more is code: put it in a Rust component."),
    ))
}

/// A scroll region in a flex row needs a bounded height: `h_full` plus `min_h_0`.
fn scroll_frame() -> Div {
    div().flex().flex_shrink_0().h_full().min_h_0()
}
