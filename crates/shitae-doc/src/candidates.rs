//! The bindings the inspector may offer for one node (mockup 03): only expressions that
//! type-check in that node's scope, so a pick can never break the document.
//!
//! Deliberately small, per the operator's decision of 2026-12-18 ("minimal typed binding
//! expressions"): paths into the props and loop variables, one level of indexing a list by
//! an int, `!` on a bool, and `==` between two ints. Anything more is a Rust component.

use crate::expr::{self, Scope};
use crate::model::{Document, Node};
use crate::value::PropType;

/// What a binding is for; decides which types qualify.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingRole {
    /// A text node's content: text or int.
    Text,
    /// `when` or a variant's condition: bool.
    Condition,
    /// What a `repeat` walks: a list.
    List,
    /// A component argument of Rust type `SharedString` or `String`: text only (an int does
    /// not convert there, unlike in a text node).
    TextOnly,
    /// A component argument of Rust type `i64`.
    Int,
}

/// The role that offers what a component argument of type `ty` accepts; `None` for a type
/// no argument can have.
pub fn argument_role(ty: &PropType) -> Option<BindingRole> {
    match ty {
        PropType::Text => Some(BindingRole::TextOnly),
        PropType::Bool => Some(BindingRole::Condition),
        PropType::Int => Some(BindingRole::Int),
        _ => None,
    }
}

/// Every name in scope at a node, with its type, outermost first.
pub(crate) fn scope_at(document: &Document, id: &str) -> Option<Vec<(String, PropType)>> {
    fn walk(node: &Node, id: &str, names: &mut Vec<(String, PropType)>) -> bool {
        let depth = names.len();
        if let Some(repeat) = &node.repeat {
            let mut scope = Scope::new();
            for (name, ty) in names.iter() {
                scope.push(name.clone(), ty.clone());
            }
            if let Ok(PropType::List(fields)) =
                expr::parse(&repeat.over).and_then(|parsed| expr::check(&parsed, &scope))
            {
                names.push((repeat.item.clone(), PropType::Record(fields)));
                if let Some(index) = &repeat.index {
                    names.push((index.clone(), PropType::Int));
                }
            }
        }
        if node.id == id || node.children.iter().any(|child| walk(child, id, names)) {
            return true;
        }
        names.truncate(depth);
        false
    }
    let mut names = vec![("props".to_owned(), PropType::Record(document.props.clone()))];
    walk(&document.root, id, &mut names).then_some(names)
}

/// Every path reachable from the names in scope, two record levels deep at most.
fn paths(names: &[(String, PropType)]) -> Vec<(String, PropType)> {
    let mut out = Vec::new();
    for (name, ty) in names {
        out.push((name.clone(), ty.clone()));
        if let PropType::Record(fields) = ty {
            for field in fields {
                let path = format!("{name}.{}", field.name);
                out.push((path.clone(), field.ty.clone()));
                if let PropType::Record(inner) = &field.ty {
                    for nested in inner {
                        out.push((format!("{path}.{}", nested.name), nested.ty.clone()));
                    }
                }
            }
        }
    }
    out
}

fn fits(role: BindingRole, ty: &PropType) -> bool {
    match role {
        BindingRole::Text => matches!(ty, PropType::Text | PropType::Int),
        BindingRole::Condition => *ty == PropType::Bool,
        BindingRole::List => matches!(ty, PropType::List(_)),
        BindingRole::TextOnly => *ty == PropType::Text,
        BindingRole::Int => *ty == PropType::Int,
    }
}

/// The expressions `role` may bind to at node `id`, each one checked, in a stable order.
/// Empty for an unknown id.
pub fn binding_candidates(document: &Document, id: &str, role: BindingRole) -> Vec<String> {
    let Some(names) = scope_at(document, id) else {
        return Vec::new();
    };
    let all = paths(&names);
    let ints: Vec<&String> = all
        .iter()
        .filter(|(_, ty)| *ty == PropType::Int)
        .map(|(path, _)| path)
        .collect();
    let mut offered: Vec<String> = Vec::new();
    for (path, ty) in &all {
        if path == "props"
            || names
                .iter()
                .any(|(name, _)| name == path && matches!(ty, PropType::Record(_)))
        {
            continue;
        }
        if fits(role, ty) {
            offered.push(path.clone());
        }
        if role == BindingRole::Condition && *ty == PropType::Bool {
            offered.push(format!("!{path}"));
        }
        // One element of a list, picked by an int: `props.options[props.selected].label`.
        if let PropType::List(fields) = ty {
            for index in &ints {
                for field in fields {
                    if fits(role, &field.ty) {
                        offered.push(format!("{path}[{index}].{}", field.name));
                    }
                }
            }
        }
    }
    if role == BindingRole::Condition {
        for (position, left) in ints.iter().enumerate() {
            for right in &ints[position + 1..] {
                // The inner name first, as written by hand: `i == props.selected`.
                offered.push(format!("{right} == {left}"));
            }
        }
    }
    let mut scope = Scope::new();
    for (name, ty) in &names {
        scope.push(name.clone(), ty.clone());
    }
    offered.retain(|source| {
        expr::parse(source)
            .and_then(|parsed| expr::check(&parsed, &scope))
            .is_ok_and(|ty| fits(role, &ty))
    });
    offered.dedup();
    offered
}

/// Props no expression in the document reads: shown in grey in the Props panel.
pub fn unused_props(document: &Document) -> Vec<String> {
    let sources: Vec<&str> = document
        .nodes()
        .into_iter()
        .flat_map(|node| node.expressions())
        .collect();
    document
        .props
        .iter()
        .map(|prop| prop.name.clone())
        .filter(|name| {
            let needle = format!("props.{name}");
            !sources.iter().any(|source| {
                source.match_indices(&needle).any(|(at, _)| {
                    let next = source[at + needle.len()..].chars().next();
                    !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
                })
            })
        })
        .collect()
}
