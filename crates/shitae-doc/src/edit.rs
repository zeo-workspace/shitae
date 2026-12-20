//! Edits: every change the designer makes is one `EditCommand` applied to a document.
//! Commands are pure (document in, document out), so undo is a stack of snapshots and a
//! save is just printing the current tree.
//!
//! A command is refused when it would add problems the document did not have — moving a
//! node out of the `repeat` whose loop variable it reads, say. An edit can therefore never
//! turn a valid document into an invalid one.

use std::mem::discriminant;

use crate::check::check_document;
use crate::model::{Document, Kind, Node, Repeat, Variant};
use crate::style::StyleOp;
use crate::value::PropDecl;

#[derive(Debug, Clone, PartialEq)]
// One command exists at a time, made by a click: boxing the inserted node would save nothing.
#[allow(clippy::large_enum_variant)]
pub enum EditCommand {
    /// Replace the node's op of the same kind as `op` (e.g. its `Gap`), or append it.
    SetStyle {
        node: String,
        op: StyleOp,
    },
    /// Remove the node's ops of the same kind as `like`.
    ClearStyle {
        node: String,
        like: StyleOp,
    },
    SetKind {
        node: String,
        kind: Kind,
    },
    SetRepeat {
        node: String,
        repeat: Option<Repeat>,
    },
    /// Draw the node only while `when` holds; `None` draws it always.
    SetWhen {
        node: String,
        when: Option<String>,
    },
    /// Append a variant: extra style applied while `when` holds.
    AddVariant {
        node: String,
        variant: Variant,
    },
    SetVariantWhen {
        node: String,
        index: usize,
        when: String,
    },
    RemoveVariant {
        node: String,
        index: usize,
    },
    /// `SetStyle` on one variant's style instead of the base style.
    SetVariantStyle {
        node: String,
        index: usize,
        op: StyleOp,
    },
    ClearVariantStyle {
        node: String,
        index: usize,
        like: StyleOp,
    },
    /// `SetStyle` on the style the node has under the pointer.
    SetHoverStyle {
        node: String,
        op: StyleOp,
    },
    ClearHoverStyle {
        node: String,
        like: StyleOp,
    },
    /// A new prop in the schema; refused when the name is taken.
    AddProp {
        prop: PropDecl,
    },
    /// Refused while anything reads the prop (the check would fail).
    RemoveProp {
        name: String,
    },
    /// Renames a prop; refused while anything reads it, like `RemoveProp`.
    RenameProp {
        from: String,
        to: String,
    },
    Rename {
        node: String,
        name: String,
    },
    Insert {
        parent: String,
        index: usize,
        node: Node,
    },
    Delete {
        node: String,
    },
    Move {
        node: String,
        parent: String,
        index: usize,
    },
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum EditError {
    #[error("no node `{0}`")]
    NoSuchNode(String),
    #[error("the root node cannot be moved or deleted")]
    Root,
    #[error("a prop named `{0}` already exists")]
    DuplicateProp(String),
    #[error("no prop named `{0}`")]
    NoSuchProp(String),
    #[error("node `{0}` has no variant {1}")]
    NoSuchVariant(String, usize),
    #[error("a node cannot move into its own subtree")]
    IntoOwnSubtree,
    #[error("id `{0}` is already used")]
    DuplicateId(String),
    #[error("the edit would make the document invalid: {0}")]
    WouldBreak(String),
}

fn find_mut<'a>(node: &'a mut Node, id: &str) -> Option<&'a mut Node> {
    if node.id == id {
        return Some(node);
    }
    node.children
        .iter_mut()
        .find_map(|child| find_mut(child, id))
}

fn contains(node: &Node, id: &str) -> bool {
    node.id == id || node.children.iter().any(|child| contains(child, id))
}

/// Detaches the node `id` from wherever it is below `node`.
fn detach(node: &mut Node, id: &str) -> Option<Node> {
    if let Some(position) = node.children.iter().position(|child| child.id == id) {
        return Some(node.children.remove(position));
    }
    node.children.iter_mut().find_map(|child| detach(child, id))
}

/// Replaces the op of the same kind as `op`, or appends it: one op per kind per list.
fn set_op(list: &mut Vec<StyleOp>, op: &StyleOp) {
    match list
        .iter_mut()
        .find(|existing| discriminant(*existing) == discriminant(op))
    {
        Some(existing) => *existing = op.clone(),
        None => list.push(op.clone()),
    }
}

fn clear_op(list: &mut Vec<StyleOp>, like: &StyleOp) {
    list.retain(|existing| discriminant(existing) != discriminant(like));
}

fn variant_mut<'a>(
    document: &'a mut Document,
    node: &str,
    index: usize,
) -> Result<&'a mut crate::model::Variant, EditError> {
    node_mut(document, node)?
        .variants
        .get_mut(index)
        .ok_or_else(|| EditError::NoSuchVariant(node.to_owned(), index))
}

fn node_mut<'a>(document: &'a mut Document, id: &str) -> Result<&'a mut Node, EditError> {
    find_mut(&mut document.root, id).ok_or_else(|| EditError::NoSuchNode(id.to_owned()))
}

/// The document after `command`, or why it was refused; `document` is never changed.
pub fn apply_command(document: &Document, command: &EditCommand) -> Result<Document, EditError> {
    let mut next = document.clone();
    match command {
        EditCommand::SetStyle { node, op } => set_op(&mut node_mut(&mut next, node)?.style, op),
        EditCommand::ClearStyle { node, like } => {
            clear_op(&mut node_mut(&mut next, node)?.style, like);
        }
        EditCommand::SetVariantStyle { node, index, op } => {
            set_op(&mut variant_mut(&mut next, node, *index)?.style, op);
        }
        EditCommand::ClearVariantStyle { node, index, like } => {
            clear_op(&mut variant_mut(&mut next, node, *index)?.style, like);
        }
        EditCommand::SetHoverStyle { node, op } => {
            set_op(&mut node_mut(&mut next, node)?.hover, op);
        }
        EditCommand::ClearHoverStyle { node, like } => {
            clear_op(&mut node_mut(&mut next, node)?.hover, like);
        }
        EditCommand::AddProp { prop } => {
            if next.props.iter().any(|existing| existing.name == prop.name) {
                return Err(EditError::DuplicateProp(prop.name.clone()));
            }
            next.props.push(prop.clone());
        }
        EditCommand::RenameProp { from, to } => {
            if from != to && next.props.iter().any(|prop| prop.name == *to) {
                return Err(EditError::DuplicateProp(to.clone()));
            }
            let prop = next
                .props
                .iter_mut()
                .find(|prop| prop.name == *from)
                .ok_or_else(|| EditError::NoSuchProp(from.clone()))?;
            prop.name = to.clone();
        }
        EditCommand::RemoveProp { name } => {
            let before = next.props.len();
            next.props.retain(|prop| prop.name != *name);
            if next.props.len() == before {
                return Err(EditError::NoSuchProp(name.clone()));
            }
        }
        EditCommand::SetKind { node, kind } => node_mut(&mut next, node)?.kind = kind.clone(),
        EditCommand::SetRepeat { node, repeat } => {
            node_mut(&mut next, node)?.repeat = repeat.clone();
        }
        EditCommand::SetWhen { node, when } => node_mut(&mut next, node)?.when = when.clone(),
        EditCommand::AddVariant { node, variant } => {
            node_mut(&mut next, node)?.variants.push(variant.clone());
        }
        EditCommand::SetVariantWhen { node, index, when } => {
            let target = node_mut(&mut next, node)?;
            let variant = target
                .variants
                .get_mut(*index)
                .ok_or_else(|| EditError::NoSuchVariant(node.clone(), *index))?;
            variant.when = when.clone();
        }
        EditCommand::RemoveVariant { node, index } => {
            let target = node_mut(&mut next, node)?;
            if *index >= target.variants.len() {
                return Err(EditError::NoSuchVariant(node.clone(), *index));
            }
            target.variants.remove(*index);
        }
        EditCommand::Rename { node, name } => node_mut(&mut next, node)?.name = name.clone(),
        EditCommand::Insert {
            parent,
            index,
            node,
        } => {
            if let Some(taken) = node_ids(node)
                .into_iter()
                .find(|id| contains(&next.root, id))
            {
                return Err(EditError::DuplicateId(taken));
            }
            let parent = node_mut(&mut next, parent)?;
            let index = (*index).min(parent.children.len());
            parent.children.insert(index, node.clone());
        }
        EditCommand::Delete { node } => {
            if next.root.id == *node {
                return Err(EditError::Root);
            }
            detach(&mut next.root, node).ok_or_else(|| EditError::NoSuchNode(node.clone()))?;
        }
        EditCommand::Move {
            node,
            parent,
            index,
        } => {
            if next.root.id == *node {
                return Err(EditError::Root);
            }
            let moving = find_mut(&mut next.root, node)
                .ok_or_else(|| EditError::NoSuchNode(node.clone()))?;
            if contains(moving, parent) {
                return Err(EditError::IntoOwnSubtree);
            }
            let detached =
                detach(&mut next.root, node).ok_or_else(|| EditError::NoSuchNode(node.clone()))?;
            let parent = node_mut(&mut next, parent)?;
            let index = (*index).min(parent.children.len());
            parent.children.insert(index, detached);
        }
    }
    let before = check_document(document);
    let after = check_document(&next);
    if let Some(new_problem) = after.iter().find(|problem| !before.contains(problem)) {
        return Err(EditError::WouldBreak(new_problem.to_string()));
    }
    Ok(next)
}

fn node_ids(node: &Node) -> Vec<String> {
    let mut ids = vec![node.id.clone()];
    for child in &node.children {
        ids.extend(node_ids(child));
    }
    ids
}

/// The parent of `id` and its position there; `None` for the root or an unknown id.
pub fn parent_of(document: &Document, id: &str) -> Option<(String, usize)> {
    fn walk(node: &Node, id: &str) -> Option<(String, usize)> {
        if let Some(position) = node.children.iter().position(|child| child.id == id) {
            return Some((node.id.clone(), position));
        }
        node.children.iter().find_map(|child| walk(child, id))
    }
    walk(&document.root, id)
}

/// An id not yet used in `document`: `<prefix>-1`, `<prefix>-2`…
pub fn fresh_id(document: &Document, prefix: &str) -> String {
    let taken: Vec<String> = node_ids(&document.root);
    (1..)
        .map(|n| format!("{prefix}-{n}"))
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or_else(|| format!("{prefix}-x"))
}

/// Undo and redo as snapshots: documents are small, and a snapshot cannot drift the way an
/// inverse command can. `T` is whatever one edit can change — the editor pairs the document
/// with its fixtures, because a props edit changes both.
#[derive(Debug)]
pub struct EditHistory<T = Document> {
    undo: Vec<T>,
    redo: Vec<T>,
}

impl<T> Default for EditHistory<T> {
    fn default() -> Self {
        EditHistory {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}

impl<T> EditHistory<T> {
    /// Call with the state as it was before an applied edit.
    pub fn record(&mut self, before: T) {
        self.undo.push(before);
        self.redo.clear();
    }

    pub fn undo(&mut self, current: T) -> Option<T> {
        let previous = self.undo.pop()?;
        self.redo.push(current);
        Some(previous)
    }

    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.redo.pop()?;
        self.undo.push(current);
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Forget everything, e.g. after the file was replaced on disk by another program.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

/// Writes `text` to `path` atomically: a temporary file beside it, then a rename, so a crash
/// mid-save never leaves half a document.
pub fn write_atomically(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("document");
    let temporary = path.with_file_name(format!(".{file_name}.shitae-tmp"));
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, path)
}
