//! The inspector's closing sections: the small styles of text, edges and placement. They come
//! last so that the sections above keep their place.

use gpui::{Context, Div, ParentElement, Styled, div, rgb};
use shitae_doc::candidates::{BindingRole, binding_candidates};
use shitae_doc::style::{BorderWidth, Color, Shadow, Size, Space, TextAlign};
use shitae_doc::{Kind, Node, StyleOp};

use crate::editor::Editor;
use crate::pickers::{Ops, find, number_picker, op_toggle, scale_stepper};
use crate::widgets::{FAINT, field, section};

/// From the next step below opaque down.
const OPACITY: [u8; 9] = [90, 80, 70, 60, 50, 40, 30, 20, 10];

pub fn detail_sections(node: &Node, ops: &Ops, cx: &mut Context<Editor>) -> Vec<Div> {
    let text = section("Text details")
        .child(field(
            "Long text",
            vec![op_toggle(
                "truncate",
                "cut with …",
                node,
                StyleOp::Truncate,
                ops,
                cx,
            )],
        ))
        .child(field(
            "Letters",
            vec![
                op_toggle("italic", "italic", node, StyleOp::Italic, ops, cx),
                op_toggle("mono", "monospaced", node, StyleOp::Mono, ops, cx),
            ],
        ))
        .child(field(
            "Lines",
            [
                ("align-left", "left", TextAlign::Left),
                ("align-center", "center", TextAlign::Center),
                ("align-right", "right", TextAlign::Right),
            ]
            .map(|(id, label, align)| {
                op_toggle(id, label, node, StyleOp::AlignText(align), ops, cx)
            })
            .into(),
        ));

    let line = BorderWidth::W1;
    let opacity = find(node, |op| match op {
        StyleOp::Opacity(percent) => Some(*percent),
        _ => None,
    });
    let edges = section("Edges and depth")
        .child(field(
            "Line at",
            [
                ("border-t", "top", StyleOp::BorderT(line)),
                ("border-r", "right", StyleOp::BorderR(line)),
                ("border-b", "bottom", StyleOp::BorderB(line)),
                ("border-l", "left", StyleOp::BorderL(line)),
            ]
            .map(|(id, label, op)| op_toggle(id, label, node, op, ops, cx))
            .into(),
        ))
        .child(field(
            "Shadow",
            [
                ("shadow-sm", "small", Shadow::Sm),
                ("shadow-md", "medium", Shadow::Md),
                ("shadow-lg", "large", Shadow::Lg),
            ]
            .map(|(id, label, shadow)| op_toggle(id, label, node, StyleOp::Shadow(shadow), ops, cx))
            .into(),
        ))
        .child(field(
            "Opacity",
            scale_stepper(
                "opacity",
                &OPACITY,
                opacity,
                |percent| format!("{percent}%"),
                StyleOp::Opacity,
                ops,
                cx,
            ),
        ))
        .child(field(
            "Pointer",
            vec![op_toggle(
                "pointer",
                "hand",
                node,
                StyleOp::Pointer,
                ops,
                cx,
            )],
        ));

    let mut place = section("Placement").child(field(
        "In the row",
        vec![op_toggle(
            "fill",
            "fill what is left",
            node,
            StyleOp::Fill,
            ops,
            cx,
        )],
    ));
    if matches!(node.kind, Kind::Row | Kind::Column) {
        place = place.child(field(
            "Children",
            vec![op_toggle(
                "wrap",
                "wrap to new lines",
                node,
                StyleOp::Wrap,
                ops,
                cx,
            )],
        ));
    }
    place = place.child(field(
        "Over others",
        vec![op_toggle(
            "absolute",
            "absolute",
            node,
            StyleOp::Absolute,
            ops,
            cx,
        )],
    ));
    if node.style.contains(&StyleOp::Absolute) {
        macro_rules! offset {
            ($label:literal, $id:literal, $op:ident) => {
                place = place.child(field(
                    $label,
                    scale_stepper(
                        $id,
                        &Space::ALL,
                        find(node, |op| match op {
                            StyleOp::$op(space) => Some(*space),
                            _ => None,
                        }),
                        |space| format!("{}_{}", $id, space.suffix()),
                        StyleOp::$op,
                        ops,
                        cx,
                    ),
                ))
            };
        }
        offset!("From top", "top", Top);
        offset!("From right", "right", Right);
        offset!("From bottom", "bottom", Bottom);
        offset!("From left", "left", Left);
    }
    vec![text, edges, place]
}

/// The styles that read a number from the view's data. Not shown where there is none.
pub fn data_section(
    editor: &Editor,
    node: &Node,
    ops: &Ops,
    cx: &mut Context<Editor>,
) -> Option<Div> {
    let mut numbers = binding_candidates(editor.document.as_ref()?, &node.id, BindingRole::Int);
    // An item picked by a number is rarely what is meant: after the plain ones.
    numbers.sort_by_key(|source| source.contains('['));
    if numbers.is_empty() {
        return None;
    }
    let share = |width: bool| {
        find(node, |op| match op {
            StyleOp::W(Size::Share(source)) if width => Some(source.clone()),
            StyleOp::H(Size::Share(source)) if !width => Some(source.clone()),
            _ => None,
        })
    };
    let palette = |fill: bool| {
        find(node, |op| match op {
            StyleOp::Bg(Color::Palette(source)) if fill => Some(source.clone()),
            StyleOp::TextColor(Color::Palette(source)) if !fill => Some(source.clone()),
            _ => None,
        })
    };
    let mut section = section("From data");
    for (label, id, current, make) in [
        (
            "Width share",
            "share-w",
            share(true),
            (|source| StyleOp::W(Size::Share(source))) as fn(String) -> StyleOp,
        ),
        ("Height share", "share-h", share(false), |source| {
            StyleOp::H(Size::Share(source))
        }),
        ("Fill color", "palette-bg", palette(true), |source| {
            StyleOp::Bg(Color::Palette(source))
        }),
        ("Text color", "palette-text", palette(false), |source| {
            StyleOp::TextColor(Color::Palette(source))
        }),
    ] {
        section = section.child(field(
            label,
            number_picker(id, &numbers, current.as_deref(), make, ops, cx),
        ));
    }
    Some(section.child(div().text_xs().text_color(rgb(FAINT)).child(
        "A share is in ten-thousandths of the parent; a color is a place in the theme's accents.",
    )))
}
