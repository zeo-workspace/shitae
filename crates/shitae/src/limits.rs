//! The inspector's last two style sections: the margin around a node, and how far it may
//! grow. Scrolling sits with the limits because it does nothing without one.

use gpui::{Context, Div, IntoElement, ParentElement, Styled, div, rgb};
use shitae_doc::style::{Size, Space};
use shitae_doc::{Kind, Node, StyleOp};

use crate::details::detail_sections;
use crate::editor::Editor;
use crate::pickers::{Ops, find, op_toggle, scale_stepper, size_controls};
use crate::widgets::{FAINT, command_button, field, section};

fn margin(
    label: &'static str,
    id: &'static str,
    current: Option<Space>,
    make: fn(Space) -> StyleOp,
    ops: &Ops,
    cx: &mut Context<Editor>,
) -> Div {
    let shown = |space: Space| format!("{id}_{}", space.suffix());
    field(
        label,
        scale_stepper(id, &Space::ALL, current, shown, make, ops, cx),
    )
}

pub fn limit_sections(node: &Node, ops: &Ops, cx: &mut Context<Editor>) -> Vec<Div> {
    let space = |pick: fn(&StyleOp) -> Option<Space>| find(node, pick);
    let size = |pick: fn(&StyleOp) -> Option<Size>| find(node, pick);
    macro_rules! pick {
        ($op:ident) => {
            |op| match op {
                StyleOp::$op(value) => Some(value.clone()),
                _ => None,
            }
        };
    }
    let margins = section("Margin")
        .child(margin("Margin", "m", space(pick!(M)), StyleOp::M, ops, cx))
        .child(margin(
            "Margin x",
            "mx",
            space(pick!(Mx)),
            StyleOp::Mx,
            ops,
            cx,
        ))
        .child(margin(
            "Margin y",
            "my",
            space(pick!(My)),
            StyleOp::My,
            ops,
            cx,
        ));

    let mut limits = section("Limits");
    for (label, id, current, make) in [
        (
            "Min width",
            "min-w",
            size(pick!(MinW)),
            StyleOp::MinW as fn(Size) -> StyleOp,
        ),
        ("Max width", "max-w", size(pick!(MaxW)), StyleOp::MaxW),
        ("Min height", "min-h", size(pick!(MinH)), StyleOp::MinH),
        ("Max height", "max-h", size(pick!(MaxH)), StyleOp::MaxH),
    ] {
        let mut controls = size_controls(id, "none", current.clone(), make, ops, cx);
        // Lets a text shrink below its own length, which cutting it with "…" needs in a row.
        if label.starts_with("Min") {
            let zero = Size::Px(0.0);
            let on = current == Some(zero.clone());
            controls.push(
                command_button(format!("{id}-0"), "0", on, ops.set(make(zero)), cx)
                    .into_any_element(),
            );
        }
        limits = limits.child(field(label, controls));
    }
    if matches!(node.kind, Kind::Div | Kind::Row | Kind::Column) {
        limits = limits
            .child(field(
                "Scroll",
                vec![
                    op_toggle("scroll-y", "Vertical", node, StyleOp::ScrollY, ops, cx),
                    op_toggle("scroll-x", "Horizontal", node, StyleOp::ScrollX, ops, cx),
                ],
            ))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(FAINT))
                    .child("Scrolling needs a limit: a height, or a max height."),
            );
    }
    let mut sections = vec![margins, limits];
    sections.extend(detail_sections(node, ops, cx));
    sections
}
