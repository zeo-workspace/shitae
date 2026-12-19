//! Binding expressions as Rust. Types come from `shitae_doc::expr::check`, so the printed
//! code type-checks whenever the document does.
//!
//! An index is the one thing that can fail at runtime (out of range). The designer draws a
//! problem box there; generated code must not panic, so a fallible expression is printed
//! inside `(|| Some(…))()` with `?` after each `get`, and its use site picks a fallback:
//! `false` for a condition, an empty text, no items for a repeat.

use shitae_doc::expr::{self, BinOp, Expr, Scope};
use shitae_doc::{PropType, Value};
use shitae_launch::scan::ArgumentType;

use crate::GenError;

pub struct Compiled {
    pub code: String,
    pub ty: PropType,
    /// Contains an index, so `code` uses `?` and must be wrapped before use.
    pub fallible: bool,
    /// A binary expression: needs parentheses as an operand.
    binary: bool,
}

pub fn compile(source: &str, scope: &Scope<PropType>) -> Result<Compiled, GenError> {
    let parsed = expr::parse(source).map_err(|error| GenError::Expr {
        source_text: source.to_owned(),
        message: error.to_string(),
    })?;
    walk(&parsed, scope).map_err(|error| GenError::Expr {
        source_text: source.to_owned(),
        message: error.to_string(),
    })
}

fn operand(compiled: &Compiled) -> String {
    if compiled.binary {
        format!("({})", compiled.code)
    } else {
        compiled.code.clone()
    }
}

fn walk(expr: &Expr, scope: &Scope<PropType>) -> Result<Compiled, expr::ExprError> {
    let ty = expr::check(expr, scope)?;
    let plain = |code: String, fallible: bool| Compiled {
        code,
        ty: ty.clone(),
        fallible,
        binary: false,
    };
    Ok(match expr {
        Expr::Literal(Value::Text(text)) => plain(format!("{text:?}"), false),
        Expr::Literal(Value::Bool(flag)) => plain(flag.to_string(), false),
        Expr::Literal(Value::Int(number)) => plain(number.to_string(), false),
        Expr::Literal(_) => plain(String::from("()"), false),
        Expr::Var(name) => plain(name.clone(), false),
        Expr::Field(base, name) => {
            let base = walk(base, scope)?;
            plain(format!("{}.{name}", base.code), base.fallible)
        }
        Expr::Index(list, index) => {
            let list = walk(list, scope)?;
            let index = walk(index, scope)?;
            plain(format!("get(&{}, {})?", list.code, index.code), true)
        }
        Expr::Len(list) => {
            let list = walk(list, scope)?;
            plain(
                format!("i64::try_from({}.len()).unwrap_or(i64::MAX)", list.code),
                list.fallible,
            )
        }
        Expr::Not(inner) => {
            let inner = walk(inner, scope)?;
            plain(format!("!{}", operand(&inner)), inner.fallible)
        }
        Expr::Binary(op, left, right) => {
            let left = walk(left, scope)?;
            let right = walk(right, scope)?;
            let symbol = match op {
                BinOp::Eq => "==",
                BinOp::Ne => "!=",
                BinOp::Lt => "<",
                BinOp::Le => "<=",
                BinOp::Gt => ">",
                BinOp::Ge => ">=",
                BinOp::And => "&&",
                BinOp::Or => "||",
            };
            // Text compares as `str`, so a `SharedString` field and a literal meet.
            let deref = if left.ty == PropType::Text { "*" } else { "" };
            Compiled {
                code: format!(
                    "{deref}{} {symbol} {deref}{}",
                    operand(&left),
                    operand(&right)
                ),
                ty,
                fallible: left.fallible || right.fallible,
                binary: true,
            }
        }
    })
}

/// A condition (`when`, a variant): a failed index counts as false.
pub fn condition(compiled: &Compiled) -> String {
    if compiled.fallible {
        format!("(|| Some({}))().unwrap_or(false)", compiled.code)
    } else {
        compiled.code.clone()
    }
}

/// A text child: text is cloned, an int is printed; a failed index gives empty text.
pub fn text(compiled: &Compiled) -> String {
    let value = match compiled.ty {
        PropType::Int => format!("{}.to_string()", compiled.code),
        _ => format!("{}.clone()", compiled.code),
    };
    match (compiled.fallible, &compiled.ty) {
        (false, PropType::Int) => format!("SharedString::from({value})"),
        (false, _) => value,
        (true, PropType::Int) => {
            format!("SharedString::from((|| Some({value}))().unwrap_or_default())")
        }
        (true, _) => format!("(|| Some({value}))().unwrap_or_default()"),
    }
}

/// A component argument, converted to the type the function takes. A failed index gives
/// the type's default (the designer draws a problem box there instead: generated code must
/// draw something and never panic).
pub fn argument(compiled: &Compiled, ty: ArgumentType) -> String {
    let fallible = |value: String| {
        if compiled.fallible {
            format!("(|| Some({value}))().unwrap_or_default()")
        } else {
            value
        }
    };
    match ty {
        // A text literal is a `&str`; a text field is already a `SharedString`.
        ArgumentType::SharedString if compiled.code.starts_with('"') => {
            format!("SharedString::from({})", compiled.code)
        }
        ArgumentType::SharedString => fallible(format!("{}.clone()", compiled.code)),
        ArgumentType::String => fallible(format!("{}.to_string()", compiled.code)),
        ArgumentType::Bool => condition(compiled),
        ArgumentType::Int => fallible(compiled.code.clone()),
    }
}

/// An int read by a style op; a failed index gives 0.
pub fn int(compiled: &Compiled) -> String {
    if compiled.fallible {
        format!("(|| Some({}))().unwrap_or_default()", compiled.code)
    } else {
        operand(compiled)
    }
}

/// The items a repeat walks: a failed index gives none.
pub fn items(compiled: &Compiled) -> String {
    if compiled.fallible {
        format!(
            "(|| Some({}.iter()))().into_iter().flatten()",
            compiled.code
        )
    } else {
        format!("{}.iter()", compiled.code)
    }
}
