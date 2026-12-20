//! The inspector's building blocks: reading a node's current op, and the two pickers every
//! style field is made of (a scale stepper and a theme-color cycle).

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, rgb};
use shitae_doc::style::{Color, Size};
use shitae_doc::{EditCommand, Node, StyleOp};

use crate::editor::Editor;
use crate::widgets::{BOUND, command_button, stepper};

pub fn find<T>(node: &Node, pick: impl Fn(&StyleOp) -> Option<T>) -> Option<T> {
    node.style.iter().find_map(pick)
}

/// Which of a node's styles the inspector edits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StyleTarget {
    #[default]
    Base,
    Variant(usize),
    /// What changes while the pointer is over the node.
    Hover,
}

/// Builds the style commands for one node, on one of its styles.
pub struct Ops {
    pub node: String,
    pub target: StyleTarget,
}

impl Ops {
    pub fn set(&self, op: StyleOp) -> Option<EditCommand> {
        let node = self.node.clone();
        Some(match self.target {
            StyleTarget::Variant(index) => EditCommand::SetVariantStyle { node, index, op },
            StyleTarget::Hover => EditCommand::SetHoverStyle { node, op },
            StyleTarget::Base => EditCommand::SetStyle { node, op },
        })
    }

    pub fn clear(&self, like: StyleOp) -> Option<EditCommand> {
        let node = self.node.clone();
        Some(match self.target {
            StyleTarget::Variant(index) => EditCommand::ClearVariantStyle { node, index, like },
            StyleTarget::Hover => EditCommand::ClearHoverStyle { node, like },
            StyleTarget::Base => EditCommand::ClearStyle { node, like },
        })
    }
}

/// A button for an op that is either there or not.
pub fn op_toggle(
    id: &'static str,
    label: &'static str,
    node: &Node,
    op: StyleOp,
    ops: &Ops,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let on = node.style.contains(&op);
    let command = if on { ops.clear(op) } else { ops.set(op) };
    command_button(id, label, on, command, cx).into_any_element()
}

/// A stepper over an ordered scale; `None` means the op is absent.
pub fn scale_stepper<T: Copy + PartialEq>(
    id: &str,
    scale: &[T],
    current: Option<T>,
    shown: impl Fn(T) -> String,
    make: impl Fn(T) -> StyleOp,
    ops: &Ops,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let position = current.and_then(|value| scale.iter().position(|item| *item == value));
    let previous = position
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| scale.get(i));
    let next = match position {
        Some(i) => scale.get(i + 1),
        None => scale.get(1).or_else(|| scale.first()),
    };
    stepper(
        id,
        current.map_or("—".to_owned(), &shown),
        previous.and_then(|value| ops.set(make(*value))),
        next.and_then(|value| ops.set(make(*value))),
        current.and_then(|value| ops.clear(make(value))),
        cx,
    )
}

/// Walks the numbers the view's data offers at a node, for a style that reads one.
pub fn number_picker(
    id: &str,
    numbers: &[String],
    current: Option<&str>,
    make: fn(String) -> StyleOp,
    ops: &Ops,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let pick = |index: usize| {
        numbers
            .get(index)
            .and_then(|source| ops.set(make(source.clone())))
    };
    let position = current.and_then(|source| numbers.iter().position(|item| item == source));
    stepper(
        id,
        current.unwrap_or("—").to_owned(),
        position.and_then(|at| at.checked_sub(1)).and_then(pick),
        pick(position.map_or(0, |at| at + 1)),
        current.and_then(|source| ops.clear(make(source.to_owned()))),
        cx,
    )
}

/// Cycles a color through `none` and every theme token.
pub fn color_picker(
    id: &str,
    current: Option<Color>,
    make: fn(Color) -> StyleOp,
    tokens: &[&str],
    ops: &Ops,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let position = match &current {
        Some(Color::Theme(name)) => tokens.iter().position(|token| token == name),
        _ => None,
    };
    let pick = |index: Option<usize>| match index.and_then(|i| tokens.get(i)) {
        Some(token) => ops.set(make(Color::Theme((*token).to_owned()))),
        None => ops.clear(make(Color::Transparent)),
    };
    let previous = match position {
        Some(0) => pick(None),
        Some(i) => pick(Some(i - 1)),
        None => pick(tokens.len().checked_sub(1)),
    };
    let next = match position {
        Some(i) if i + 1 < tokens.len() => pick(Some(i + 1)),
        Some(_) => pick(None),
        None => pick(Some(0)),
    };
    let shown = match &current {
        Some(Color::Theme(name)) => name.clone(),
        Some(Color::Palette(source)) => format!("palette {source}"),
        Some(Color::Rgb(value)) => format!("#{value:06x}"),
        Some(Color::Transparent) => "transparent".to_owned(),
        None => "none".to_owned(),
    };
    stepper(id, shown, previous, next, None, cx)
}

/// The buttons of one width or height; `absent` is what no op at all reads as.
pub fn size_controls(
    id: &str,
    absent: &'static str,
    current: Option<Size>,
    make: fn(Size) -> StyleOp,
    ops: &Ops,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let mut controls = vec![
        command_button(
            format!("{id}-auto"),
            absent,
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
    controls
}
