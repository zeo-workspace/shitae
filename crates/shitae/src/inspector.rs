//! The inspector's style sections (mockup 01, right column): layout, spacing, size, style
//! and text. Each control is one `EditCommand` on the selected node.

use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, rgb};
use shitae_doc::style::{
    Align, BorderWidth, Color, Justify, Radius, Size, Space, TextSize, Weight,
};
use shitae_doc::{EditCommand, Kind, Node, StyleOp};

use crate::editor::Editor;
use crate::pickers::{Ops, color_picker, find, scale_stepper};
use crate::widgets::{BOUND, FAINT, command_button, field, section, stepper};

pub fn style_sections(editor: &Editor, node: &Node, cx: &mut Context<Editor>) -> Vec<Div> {
    let ops = Ops {
        node: node.id.clone(),
        variant: editor.style_target_of(node),
    };
    let tokens = editor.theme.token_names();
    let mut sections = Vec::new();

    let is_container = matches!(node.kind, Kind::Div | Kind::Row | Kind::Column);
    if is_container {
        let kind_button = |label: &'static str, kind: Kind, cx: &mut Context<Editor>| {
            let command = EditCommand::SetKind {
                node: node.id.clone(),
                kind: kind.clone(),
            };
            command_button(
                format!("kind-{label}"),
                label,
                node.kind == kind,
                Some(command),
                cx,
            )
            .into_any_element()
        };
        let direction = vec![
            kind_button("Block", Kind::Div, cx),
            kind_button("Row", Kind::Row, cx),
            kind_button("Column", Kind::Column, cx),
        ];
        let align_now = find(node, |op| match op {
            StyleOp::Align(value) => Some(*value),
            _ => None,
        });
        let mut align: Vec<AnyElement> = [
            ("Start", Align::Start),
            ("Center", Align::Center),
            ("End", Align::End),
        ]
        .into_iter()
        .map(|(label, value)| {
            command_button(
                format!("align-{label}"),
                label,
                align_now == Some(value),
                ops.set(StyleOp::Align(value)),
                cx,
            )
            .into_any_element()
        })
        .collect();
        align.push(
            command_button(
                "align-clear",
                "×",
                false,
                align_now.and(ops.clear(StyleOp::Align(Align::Start))),
                cx,
            )
            .into_any_element(),
        );
        let justify_now = find(node, |op| match op {
            StyleOp::Justify(value) => Some(*value),
            _ => None,
        });
        let mut justify: Vec<AnyElement> = [
            ("Start", Justify::Start),
            ("Center", Justify::Center),
            ("End", Justify::End),
            ("Between", Justify::Between),
        ]
        .into_iter()
        .map(|(label, value)| {
            command_button(
                format!("justify-{label}"),
                label,
                justify_now == Some(value),
                ops.set(StyleOp::Justify(value)),
                cx,
            )
            .into_any_element()
        })
        .collect();
        justify.push(
            command_button(
                "justify-clear",
                "×",
                false,
                justify_now.and(ops.clear(StyleOp::Justify(Justify::Start))),
                cx,
            )
            .into_any_element(),
        );
        let gap = find(node, |op| match op {
            StyleOp::Gap(value) => Some(*value),
            _ => None,
        });
        sections.push(
            section("Layout")
                .child(field("Direction", direction))
                .child(field("Align", align))
                .child(field("Justify", justify))
                .child(field(
                    "Gap",
                    scale_stepper(
                        "gap",
                        &Space::ALL,
                        gap,
                        |s| format!("gap_{}", s.suffix()),
                        StyleOp::Gap,
                        &ops,
                        cx,
                    ),
                )),
        );
    }

    let spacing = |pick: fn(&StyleOp) -> Option<Space>| find(node, pick);
    sections.push(
        section("Spacing")
            .child(field(
                "Padding",
                scale_stepper(
                    "p",
                    &Space::ALL,
                    spacing(|op| {
                        if let StyleOp::P(s) = op {
                            Some(*s)
                        } else {
                            None
                        }
                    }),
                    |s| format!("p_{}", s.suffix()),
                    StyleOp::P,
                    &ops,
                    cx,
                ),
            ))
            .child(field(
                "Padding x",
                scale_stepper(
                    "px",
                    &Space::ALL,
                    spacing(|op| {
                        if let StyleOp::Px(s) = op {
                            Some(*s)
                        } else {
                            None
                        }
                    }),
                    |s| format!("px_{}", s.suffix()),
                    StyleOp::Px,
                    &ops,
                    cx,
                ),
            ))
            .child(field(
                "Padding y",
                scale_stepper(
                    "py",
                    &Space::ALL,
                    spacing(|op| {
                        if let StyleOp::Py(s) = op {
                            Some(*s)
                        } else {
                            None
                        }
                    }),
                    |s| format!("py_{}", s.suffix()),
                    StyleOp::Py,
                    &ops,
                    cx,
                ),
            )),
    );

    let size_field = |label: &'static str,
                      id: &str,
                      current: Option<Size>,
                      make: fn(Size) -> StyleOp,
                      cx: &mut Context<Editor>| {
        let mut controls = vec![
            command_button(
                format!("{id}-auto"),
                "auto",
                current.is_none(),
                current.as_ref().and(ops.clear(make(Size::Auto))),
                cx,
            )
            .into_any_element(),
            command_button(
                format!("{id}-fill"),
                "fill",
                current == Some(Size::Full),
                ops.set(make(Size::Full)),
                cx,
            )
            .into_any_element(),
        ];
        match current {
            Some(Size::Px(value)) => controls.extend(stepper(
                &format!("{id}-px"),
                format!("{value:.0} px"),
                (value > 8.0)
                    .then(|| ops.set(make(Size::Px(value - 8.0))))
                    .flatten(),
                ops.set(make(Size::Px(value + 8.0))),
                None,
                cx,
            )),
            // Bound to data: shown, not editable here.
            Some(Size::Share(source)) => controls.push(
                div()
                    .text_xs()
                    .text_color(rgb(BOUND))
                    .child(format!("share {source}"))
                    .into_any_element(),
            ),
            _ => controls.push(
                command_button(
                    format!("{id}-px"),
                    "px",
                    false,
                    ops.set(make(Size::Px(240.0))),
                    cx,
                )
                .into_any_element(),
            ),
        }
        field(label, controls)
    };
    let width = find(node, |op| {
        if let StyleOp::W(s) = op {
            Some(s.clone())
        } else {
            None
        }
    });
    let height = find(node, |op| {
        if let StyleOp::H(s) = op {
            Some(s.clone())
        } else {
            None
        }
    });
    sections.push(
        section("Size")
            .child(size_field("Width", "w", width, StyleOp::W, cx))
            .child(size_field("Height", "h", height, StyleOp::H, cx)),
    );

    let color = |pick: fn(&StyleOp) -> Option<Color>| find(node, pick);
    let border = find(node, |op| {
        if let StyleOp::Border(w) = op {
            Some(*w)
        } else {
            None
        }
    });
    let border_controls: Vec<AnyElement> = vec![
        command_button(
            "border-none",
            "none",
            border.is_none(),
            border.and(ops.clear(StyleOp::Border(BorderWidth::W1))),
            cx,
        )
        .into_any_element(),
        command_button(
            "border-1",
            "1 px",
            border == Some(BorderWidth::W1),
            ops.set(StyleOp::Border(BorderWidth::W1)),
            cx,
        )
        .into_any_element(),
        command_button(
            "border-2",
            "2 px",
            border == Some(BorderWidth::W2),
            ops.set(StyleOp::Border(BorderWidth::W2)),
            cx,
        )
        .into_any_element(),
    ];
    let radius = find(node, |op| {
        if let StyleOp::Rounded(r) = op {
            Some(*r)
        } else {
            None
        }
    });
    sections.push(
        section("Style")
            .child(field(
                "Background",
                color_picker(
                    "bg",
                    color(|op| {
                        if let StyleOp::Bg(c) = op {
                            Some(c.clone())
                        } else {
                            None
                        }
                    }),
                    StyleOp::Bg,
                    &tokens,
                    &ops,
                    cx,
                ),
            ))
            .child(field("Border", border_controls))
            .child(field(
                "Border color",
                color_picker(
                    "border-color",
                    color(|op| {
                        if let StyleOp::BorderColor(c) = op {
                            Some(c.clone())
                        } else {
                            None
                        }
                    }),
                    StyleOp::BorderColor,
                    &tokens,
                    &ops,
                    cx,
                ),
            ))
            .child(field(
                "Radius",
                scale_stepper(
                    "radius",
                    &Radius::ALL,
                    radius,
                    |r| format!("rounded_{}", r.suffix()),
                    StyleOp::Rounded,
                    &ops,
                    cx,
                ),
            ))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(FAINT))
                    .child("Theme colors follow every theme; a fixed hex does not."),
            ),
    );

    let text_size = find(node, |op| {
        if let StyleOp::TextSize(t) = op {
            Some(*t)
        } else {
            None
        }
    });
    let weight = find(node, |op| {
        if let StyleOp::Weight(w) = op {
            Some(*w)
        } else {
            None
        }
    });
    sections.push(
        section("Text")
            .child(field(
                "Size",
                scale_stepper(
                    "text-size",
                    &TextSize::ALL,
                    text_size,
                    |t| format!("text_{}", t.suffix()),
                    StyleOp::TextSize,
                    &ops,
                    cx,
                ),
            ))
            .child(field(
                "Weight",
                scale_stepper(
                    "weight",
                    &Weight::ALL,
                    weight,
                    |w| format!("{:?}", w).to_lowercase(),
                    StyleOp::Weight,
                    &ops,
                    cx,
                ),
            ))
            .child(field(
                "Color",
                color_picker(
                    "text-color",
                    color(|op| {
                        if let StyleOp::TextColor(c) = op {
                            Some(c.clone())
                        } else {
                            None
                        }
                    }),
                    StyleOp::TextColor,
                    &tokens,
                    &ops,
                    cx,
                ),
            )),
    );
    sections
}
