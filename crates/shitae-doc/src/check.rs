//! Whole-document validation: ids are unique, and every expression parses and has the type
//! its place needs. A document that passes can be drawn for any fixture that fits its schema.

use std::collections::HashSet;

use crate::expr::{self, Scope};
use crate::model::{Content, Document, Kind, Node};
use crate::value::PropType;

/// One problem found in a document, tied to the node it is in.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub node_id: String,
    pub message: String,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "node `{}`: {}", self.node_id, self.message)
    }
}

/// All problems in `document`; empty means it is valid.
pub fn check_document(document: &Document) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut seen = HashSet::new();
    for node in document.nodes() {
        if !seen.insert(node.id.as_str()) {
            diagnostics.push(Diagnostic {
                node_id: node.id.clone(),
                message: "duplicate id".into(),
            });
        }
    }
    check_prop_names(&document.props, &document.root.id, &mut diagnostics);
    let mut scope = Scope::new();
    scope.push("props", PropType::Record(document.props.clone()));
    check_node(&document.root, &mut scope, &mut diagnostics);
    diagnostics
}

/// Prop names become Rust field names in the generated struct: snake-case identifiers,
/// unique per record. Reported on the root, the node that owns the schema.
fn check_prop_names(
    props: &[crate::value::PropDecl],
    root: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut seen = HashSet::new();
    for prop in props {
        let mut chars = prop.name.chars();
        let valid = chars
            .next()
            .is_some_and(|first| first.is_ascii_lowercase() || first == '_')
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !valid {
            diagnostics.push(Diagnostic {
                node_id: root.to_owned(),
                message: format!("prop `{}` is not a snake_case identifier", prop.name),
            });
        }
        if !seen.insert(prop.name.as_str()) {
            diagnostics.push(Diagnostic {
                node_id: root.to_owned(),
                message: format!("prop `{}` is declared twice", prop.name),
            });
        }
        if let PropType::List(fields) | PropType::Record(fields) = &prop.ty {
            check_prop_names(fields, root, diagnostics);
        }
    }
}

fn expect_type(
    node: &Node,
    source: &str,
    wanted: &[PropType],
    role: &str,
    scope: &Scope<PropType>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<PropType> {
    let report = |message: String, diagnostics: &mut Vec<Diagnostic>| {
        diagnostics.push(Diagnostic {
            node_id: node.id.clone(),
            message: format!("{role} `{source}`: {message}"),
        });
    };
    let parsed = match expr::parse(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            report(error.to_string(), diagnostics);
            return None;
        }
    };
    match expr::check(&parsed, scope) {
        Ok(found) if wanted.is_empty() || wanted.contains(&found) => Some(found),
        Ok(found) => {
            let names: Vec<String> = wanted.iter().map(PropType::describe).collect();
            report(
                format!("needs {}, found {}", names.join(" or "), found.describe()),
                diagnostics,
            );
            None
        }
        Err(error) => {
            report(error.to_string(), diagnostics);
            None
        }
    }
}

fn check_node(node: &Node, scope: &mut Scope<PropType>, diagnostics: &mut Vec<Diagnostic>) {
    // `repeat` binds its names for the node itself and its subtree.
    let mut pushed = 0;
    if let Some(repeat) = &node.repeat {
        let list = expect_type(node, &repeat.over, &[], "repeat over", scope, diagnostics);
        match list {
            Some(PropType::List(fields)) => {
                scope.push(repeat.item.clone(), PropType::Record(fields));
                pushed += 1;
                if let Some(index) = &repeat.index {
                    scope.push(index.clone(), PropType::Int);
                    pushed += 1;
                }
            }
            Some(other) => diagnostics.push(Diagnostic {
                node_id: node.id.clone(),
                message: format!(
                    "repeat over `{}`: needs a list, found {}",
                    repeat.over,
                    other.describe()
                ),
            }),
            None => {}
        }
    }
    if let Some(condition) = &node.when {
        expect_type(
            node,
            condition,
            &[PropType::Bool],
            "when",
            scope,
            diagnostics,
        );
    }
    for variant in &node.variants {
        expect_type(
            node,
            &variant.when,
            &[PropType::Bool],
            "variant when",
            scope,
            diagnostics,
        );
    }
    for source in node.style_ops().filter_map(crate::StyleOp::expression) {
        expect_type(node, source, &[PropType::Int], "style", scope, diagnostics);
    }
    let opaque_past = |op: &crate::StyleOp| matches!(op, crate::StyleOp::Opacity(101..));
    if node.style_ops().any(opaque_past) {
        diagnostics.push(Diagnostic {
            node_id: node.id.clone(),
            message: "opacity goes from 0 to 100".into(),
        });
    }
    if node.hover.iter().any(crate::StyleOp::scrolls) {
        diagnostics.push(Diagnostic {
            node_id: node.id.clone(),
            message: "a hover style cannot scroll; put the scroll in `style`".into(),
        });
    }
    if let Kind::Text(Content::Bind(source)) = &node.kind {
        expect_type(
            node,
            source,
            &[PropType::Text, PropType::Int],
            "text",
            scope,
            diagnostics,
        );
    }
    if let Kind::Component { props, .. } = &node.kind {
        // The argument types live in the project's Rust, which only a launcher links; here
        // each expression must resolve in scope, and the launcher checks the rest when drawing.
        for (argument, source) in props {
            expect_type(
                node,
                source,
                &[],
                &format!("component argument `{argument}`"),
                scope,
                diagnostics,
            );
        }
    }
    // Text and components draw their own content; children there would be lost in the
    // generated code and reorder the canvas, so a drop or a kind change may not create them.
    if matches!(node.kind, Kind::Text(_) | Kind::Component { .. }) && !node.children.is_empty() {
        diagnostics.push(Diagnostic {
            node_id: node.id.clone(),
            message: "a text or component node cannot hold children".into(),
        });
    }
    for child in &node.children {
        check_node(child, scope, diagnostics);
    }
    for _ in 0..pushed {
        scope.pop();
    }
}
