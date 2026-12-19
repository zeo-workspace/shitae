//! The `.shitae` document: a props schema and a tree of nodes, stored as RON.
//!
//! RON was chosen by the operator on 2026-12-18. Shitae prints it in one canonical form
//! (`Document::to_ron`), so a save only changes the lines an edit touched. serde drops RON
//! comments; `Document::to_ron_keeping` carries them over from the text that was read.
//!
//! A field this version does not know is an error, never skipped: a save prints only what the
//! model holds, so a skipped field would be erased from the file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::comments::carry_comments;
use crate::style::StyleOp;
use crate::value::PropDecl;

/// The document format version this crate reads and writes.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Format version; a file from a newer Shitae is refused rather than misread.
    pub shitae: u32,
    /// The view's name; the generated function and props struct derive from it.
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<PropDecl>,
    pub root: Node,
}

/// One element of the view.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// Stable identity: survives renames and moves, so selection, undo and diffs key on it.
    pub id: String,
    /// The layer name shown to the designer.
    pub name: String,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub style: Vec<StyleOp>,
    /// Extra styles applied only while a condition holds (selected, hovered…).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<Variant>,
    /// Styles applied while the pointer is over the node; GPUI does this without a redraw of
    /// the view, so it is not a variant.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hover: Vec<StyleOp>,
    /// The node (and its subtree) is drawn only while this bool expression holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// Draw the node once per element of a list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

impl Node {
    /// Every style op of the node: base, variants, hover.
    pub fn style_ops(&self) -> impl Iterator<Item = &StyleOp> {
        self.style
            .iter()
            .chain(self.variants.iter().flat_map(|variant| &variant.style))
            .chain(&self.hover)
    }

    /// Whether the node scrolls, always or in some variant.
    pub fn scrolls(&self) -> bool {
        self.style_ops().any(StyleOp::scrolls)
    }

    /// Every expression the node itself reads, children not included.
    pub fn expressions(&self) -> Vec<&str> {
        let mut sources: Vec<&str> = Vec::new();
        sources.extend(self.when.as_deref());
        sources.extend(self.repeat.as_ref().map(|repeat| repeat.over.as_str()));
        sources.extend(self.variants.iter().map(|variant| variant.when.as_str()));
        sources.extend(self.style_ops().filter_map(StyleOp::expression));
        match &self.kind {
            Kind::Text(Content::Bind(source)) => sources.push(source),
            Kind::Component { props, .. } => sources.extend(props.values().map(String::as_str)),
            _ => {}
        }
        sources
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum Kind {
    /// A plain `div()`.
    Div,
    /// `div().flex().flex_row().items_center()` — what Zed's `h_flex()` builds.
    Row,
    /// `div().flex().flex_col()` — what Zed's `v_flex()` builds.
    Column,
    /// A text run.
    Text(Content),
    /// A hand-written Rust component: drawn by the project launcher (`shitae launch`), which
    /// links the project's code, and as a placeholder anywhere else.
    Component {
        /// The registered name: the Rust function's name, unique in the project.
        name: String,
        /// Each argument the component takes, by name, as an expression read in this node's
        /// scope (`option.label`, `i == props.selected`).
        props: BTreeMap<String, String>,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Content {
    Literal(String),
    /// A text or int expression, e.g. `props.title`.
    Bind(String),
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub when: String,
    pub style: Vec<StyleOp>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    /// A list expression, e.g. `props.options`.
    pub over: String,
    /// The name each element is bound to inside the subtree.
    pub item: String,
    /// An optional name for the element's position (an int).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<String>,
}

/// Only the version, read before the rest: a newer file should be refused for being newer, not
/// for the first field this version does not know.
#[derive(Deserialize)]
struct Header {
    shitae: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum DocError {
    #[error("cannot parse the document: {0}")]
    Parse(String),
    #[error("cannot print the document: {0}")]
    Print(String),
    #[error("format version {found} is newer than this Shitae reads ({FORMAT_VERSION})")]
    Version { found: u32 },
}

impl Document {
    pub fn from_ron(text: &str) -> Result<Document, DocError> {
        let parse_error = |error: ron::error::SpannedError| DocError::Parse(error.to_string());
        let header: Header = ron::from_str(text).map_err(parse_error)?;
        if header.shitae > FORMAT_VERSION {
            return Err(DocError::Version {
                found: header.shitae,
            });
        }
        ron::from_str(text).map_err(parse_error)
    }

    /// The canonical text of this document: printing it twice gives the same bytes.
    pub fn to_ron(&self) -> Result<String, DocError> {
        let config = ron::ser::PrettyConfig::new()
            .indentor("    ")
            .struct_names(false)
            .separate_tuple_members(false)
            .enumerate_arrays(false);
        let mut text = ron::ser::to_string_pretty(self, config)
            .map_err(|error| DocError::Print(error.to_string()))?;
        text.push('\n');
        Ok(text)
    }

    /// The canonical text with the comments of `source`, the text this document was read from.
    /// Should the result not read back as this document, the plain canonical text is returned:
    /// losing comments is better than writing a broken file.
    pub fn to_ron_keeping(&self, source: &str) -> Result<String, DocError> {
        let printed = self.to_ron()?;
        let carried = carry_comments(source, &printed);
        match Document::from_ron(&carried) {
            Ok(reread) if reread == *self => Ok(carried),
            _ => Ok(printed),
        }
    }

    /// Every node, depth first, root included.
    pub fn nodes(&self) -> Vec<&Node> {
        fn walk<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
            out.push(node);
            for child in &node.children {
                walk(child, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }
}
