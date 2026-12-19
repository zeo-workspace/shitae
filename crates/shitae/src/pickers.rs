//! The inspector's building blocks: reading a node's current op, and the two pickers every
//! style field is made of (a scale stepper and a theme-color cycle).

use gpui::{AnyElement, Context};
use shitae_doc::style::Color;
use shitae_doc::{EditCommand, Node, StyleOp};

use crate::editor::Editor;
use crate::widgets::stepper;

pub fn find<T>(node: &Node, pick: impl Fn(&StyleOp) -> Option<T>) -> Option<T> {
    node.style.iter().find_map(pick)
}

/// Builds the style commands for one node: its base style, or one variant's.
pub struct Ops {
    pub node: String,
    pub variant: Option<usize>,
}

impl Ops {
    pub fn set(&self, op: StyleOp) -> Option<EditCommand> {
        let node = self.node.clone();
        Some(match self.variant {
            Some(index) => EditCommand::SetVariantStyle { node, index, op },
            None => EditCommand::SetStyle { node, op },
        })
    }

    pub fn clear(&self, like: StyleOp) -> Option<EditCommand> {
        let node = self.node.clone();
        Some(match self.variant {
            Some(index) => EditCommand::ClearVariantStyle { node, index, like },
            None => EditCommand::ClearStyle { node, like },
        })
    }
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
