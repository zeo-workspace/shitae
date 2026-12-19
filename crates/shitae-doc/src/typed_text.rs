//! What a person typed into a text node's field: a binding, or just words.
//!
//! Expressions need quotes around text, people do not type them: `Skip` in a bound field is
//! the word, not a name that does not exist (found in the operator's first test, 2026-12-19).

use crate::candidates::scope_at;
use crate::expr::{self, Expr, Scope};
use crate::model::{Content, Document};
use crate::value::{PropType, Value};

/// The content of text node `id` after `typed` was entered in its bound field. Words become
/// a literal; an attempt at an expression stays one even when wrong, so the edit is refused
/// with the reason instead of a misspelled path showing up as text.
pub fn typed_content(document: &Document, id: &str, typed: &str) -> Content {
    let names = scope_at(document, id).unwrap_or_default();
    let mut scope = Scope::new();
    for (name, ty) in &names {
        scope.push(name.clone(), ty.clone());
    }
    let found = expr::parse(typed).and_then(|parsed| expr::check(&parsed, &scope));
    let binds = matches!(found, Ok(PropType::Text | PropType::Int))
        || typed.contains('"')
        || names.iter().any(|(name, _)| reads(typed, name));
    if binds {
        Content::Bind(typed.to_owned())
    } else {
        Content::Literal(typed.to_owned())
    }
}

/// Whether `typed` goes into `name`, as in `name.field` or `name[0]`. A sentence that merely
/// contains the word, or ends with it, does not.
fn reads(typed: &str, name: &str) -> bool {
    let in_name = |c: char| c.is_alphanumeric() || c == '_';
    typed.match_indices(name).any(|(at, _)| {
        if typed[..at].chars().next_back().is_some_and(in_name) {
            return false;
        }
        let mut after = typed[at + name.len()..].chars();
        match after.next() {
            Some('[') => true,
            Some('.') => after.next().is_some_and(in_name),
            _ => false,
        }
    })
}

/// The other side of the literal/bound switch, with the drawn text unchanged where it can be:
/// words become a quoted expression, and back. `None` when the words hold a quote, which the
/// expression language cannot write.
pub fn switched(content: &Content) -> Option<Content> {
    match content {
        Content::Literal(text) if text.contains('"') => None,
        Content::Literal(text) => Some(Content::Bind(format!("\"{text}\""))),
        Content::Bind(source) => Some(Content::Literal(match expr::parse(source) {
            Ok(Expr::Literal(Value::Text(text))) => text,
            _ => source.clone(),
        })),
    }
}
