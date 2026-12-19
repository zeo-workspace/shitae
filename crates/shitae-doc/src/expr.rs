//! The binding expression language, minimal on purpose (operator decision, 2026-12-18):
//! paths into props and loop variables, indexing, `len(..)`, comparison, `!`, `&&`, `||`
//! and literals. Every expression is type-checked against the props schema before it is
//! drawn; anything needing more logic belongs in a Rust component.
//!
//! Grammar:
//! ```text
//! expr    := and ("||" and)*
//! and     := cmp ("&&" cmp)*
//! cmp     := unary (("=="|"!="|"<"|"<="|">"|">=") unary)?
//! unary   := "!" unary | postfix
//! postfix := primary ("." ident | "[" expr "]")*
//! primary := int | string | "true" | "false" | ident | "len" "(" expr ")" | "(" expr ")"
//! ```

use crate::value::{PropType, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Value),
    Var(String),
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Len(Box<Expr>),
    Not(Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ExprError {
    #[error("`{source_text}` at {offset}: {message}")]
    Parse {
        source_text: String,
        offset: usize,
        message: String,
    },
    #[error("type error: {0}")]
    Type(String),
    #[error("evaluation error: {0}")]
    Eval(String),
}

/// Names visible to an expression, innermost last: `props`, then each `repeat`'s item and
/// index. Used with `PropType` to check and with `Value` to evaluate.
#[derive(Debug, Clone)]
pub struct Scope<T> {
    bindings: Vec<(String, T)>,
}

impl<T> Scope<T> {
    pub fn new() -> Self {
        Scope {
            bindings: Vec::new(),
        }
    }

    pub fn push(&mut self, name: impl Into<String>, value: T) {
        self.bindings.push((name.into(), value));
    }

    pub fn pop(&mut self) {
        self.bindings.pop();
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.bindings
            .iter()
            .rev()
            .find(|(bound, _)| bound == name)
            .map(|(_, value)| value)
    }
}

impl<T> Default for Scope<T> {
    fn default() -> Self {
        Scope::new()
    }
}

pub fn parse(source: &str) -> Result<Expr, ExprError> {
    let tokens = lex(source)?;
    let mut parser = Parser {
        source,
        tokens,
        cursor: 0,
    };
    let expr = parser.or()?;
    match parser.peek() {
        None => Ok(expr),
        Some((offset, token)) => Err(parser.error(*offset, format!("unexpected {token:?}"))),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Int(i64),
    Str(String),
    Ident(String),
    Symbol(&'static str),
}

const SYMBOLS: [&str; 15] = [
    "==", "!=", "<=", ">=", "&&", "||", "<", ">", "!", ".", "[", "]", "(", ")", ",",
];

fn lex(source: &str) -> Result<Vec<(usize, Token)>, ExprError> {
    let error = |offset: usize, message: &str| ExprError::Parse {
        source_text: source.to_owned(),
        offset,
        message: message.to_owned(),
    };
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_whitespace() {
            index += 1;
        } else if byte.is_ascii_digit() {
            let start = index;
            while index < bytes.len() && bytes[index].is_ascii_digit() {
                index += 1;
            }
            let number = source[start..index]
                .parse()
                .map_err(|_| error(start, "integer out of range"))?;
            tokens.push((start, Token::Int(number)));
        } else if byte == b'"' {
            let start = index;
            index += 1;
            let text_start = index;
            while index < bytes.len() && bytes[index] != b'"' {
                index += 1;
            }
            if index >= bytes.len() {
                return Err(error(start, "unterminated string"));
            }
            tokens.push((start, Token::Str(source[text_start..index].to_owned())));
            index += 1;
        } else if byte.is_ascii_alphabetic() || byte == b'_' {
            let start = index;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
            {
                index += 1;
            }
            tokens.push((start, Token::Ident(source[start..index].to_owned())));
        } else if let Some(symbol) = SYMBOLS.iter().find(|s| source[index..].starts_with(**s)) {
            tokens.push((index, Token::Symbol(symbol)));
            index += symbol.len();
        } else {
            return Err(error(index, "unexpected character"));
        }
    }
    Ok(tokens)
}

struct Parser<'a> {
    source: &'a str,
    tokens: Vec<(usize, Token)>,
    cursor: usize,
}

impl Parser<'_> {
    fn error(&self, offset: usize, message: String) -> ExprError {
        ExprError::Parse {
            source_text: self.source.to_owned(),
            offset,
            message,
        }
    }

    fn peek(&self) -> Option<&(usize, Token)> {
        self.tokens.get(self.cursor)
    }

    fn eat(&mut self, symbol: &str) -> bool {
        if matches!(self.peek(), Some((_, Token::Symbol(s))) if *s == symbol) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, symbol: &str) -> Result<(), ExprError> {
        if self.eat(symbol) {
            return Ok(());
        }
        let offset = self.peek().map_or(self.source.len(), |(offset, _)| *offset);
        Err(self.error(offset, format!("expected `{symbol}`")))
    }

    fn or(&mut self) -> Result<Expr, ExprError> {
        let mut left = self.and()?;
        while self.eat("||") {
            left = Expr::Binary(BinOp::Or, Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, ExprError> {
        let mut left = self.comparison()?;
        while self.eat("&&") {
            left = Expr::Binary(BinOp::And, Box::new(left), Box::new(self.comparison()?));
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr, ExprError> {
        let left = self.unary()?;
        let ops = [
            ("==", BinOp::Eq),
            ("!=", BinOp::Ne),
            ("<=", BinOp::Le),
            (">=", BinOp::Ge),
            ("<", BinOp::Lt),
            (">", BinOp::Gt),
        ];
        for (symbol, op) in ops {
            if self.eat(symbol) {
                return Ok(Expr::Binary(op, Box::new(left), Box::new(self.unary()?)));
            }
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, ExprError> {
        if self.eat("!") {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, ExprError> {
        let mut expr = self.primary()?;
        loop {
            if self.eat(".") {
                match self.tokens.get(self.cursor).cloned() {
                    Some((_, Token::Ident(name))) => {
                        self.cursor += 1;
                        expr = Expr::Field(Box::new(expr), name);
                    }
                    other => {
                        let offset = other.map_or(self.source.len(), |(offset, _)| offset);
                        return Err(self.error(offset, "expected a field name".into()));
                    }
                }
            } else if self.eat("[") {
                let index = self.or()?;
                self.expect("]")?;
                expr = Expr::Index(Box::new(expr), Box::new(index));
            } else {
                return Ok(expr);
            }
        }
    }

    fn primary(&mut self) -> Result<Expr, ExprError> {
        let Some((offset, token)) = self.tokens.get(self.cursor).cloned() else {
            return Err(self.error(self.source.len(), "expected an expression".into()));
        };
        self.cursor += 1;
        match token {
            Token::Int(number) => Ok(Expr::Literal(Value::Int(number))),
            Token::Str(text) => Ok(Expr::Literal(Value::Text(text))),
            Token::Ident(name) if name == "true" => Ok(Expr::Literal(Value::Bool(true))),
            Token::Ident(name) if name == "false" => Ok(Expr::Literal(Value::Bool(false))),
            Token::Ident(name) if name == "len" => {
                self.expect("(")?;
                let inner = self.or()?;
                self.expect(")")?;
                Ok(Expr::Len(Box::new(inner)))
            }
            Token::Ident(name) => Ok(Expr::Var(name)),
            Token::Symbol("(") => {
                let inner = self.or()?;
                self.expect(")")?;
                Ok(inner)
            }
            other => Err(self.error(offset, format!("unexpected {other:?}"))),
        }
    }
}

fn field_type(fields: &[crate::value::PropDecl], name: &str) -> Result<PropType, ExprError> {
    fields
        .iter()
        .find(|field| field.name == name)
        .map(|field| field.ty.clone())
        .ok_or_else(|| ExprError::Type(format!("no field `{name}`")))
}

/// The type `expr` yields in `scope`, or why it does not type-check.
pub fn check(expr: &Expr, scope: &Scope<PropType>) -> Result<PropType, ExprError> {
    let mismatch = |what: &str, found: &PropType| {
        ExprError::Type(format!("{what}, found {}", found.describe()))
    };
    match expr {
        Expr::Literal(Value::Text(_)) => Ok(PropType::Text),
        Expr::Literal(Value::Bool(_)) => Ok(PropType::Bool),
        Expr::Literal(Value::Int(_)) => Ok(PropType::Int),
        Expr::Literal(other) => Err(ExprError::Type(format!(
            "no literal of type {}",
            other.type_name()
        ))),
        Expr::Var(name) => scope
            .get(name)
            .cloned()
            .ok_or_else(|| ExprError::Type(format!("unknown name `{name}`"))),
        Expr::Field(base, name) => match check(base, scope)? {
            PropType::Record(fields) => field_type(&fields, name),
            other => Err(mismatch(&format!("`.{name}` needs a record"), &other)),
        },
        Expr::Index(base, index) => {
            let index_type = check(index, scope)?;
            if index_type != PropType::Int {
                return Err(mismatch("an index must be an int", &index_type));
            }
            match check(base, scope)? {
                PropType::List(fields) => Ok(PropType::Record(fields)),
                other => Err(mismatch("indexing needs a list", &other)),
            }
        }
        Expr::Len(inner) => match check(inner, scope)? {
            PropType::List(_) => Ok(PropType::Int),
            other => Err(mismatch("len() needs a list", &other)),
        },
        Expr::Not(inner) => match check(inner, scope)? {
            PropType::Bool => Ok(PropType::Bool),
            other => Err(mismatch("`!` needs a bool", &other)),
        },
        Expr::Binary(op, left, right) => {
            let (left, right) = (check(left, scope)?, check(right, scope)?);
            match op {
                BinOp::And | BinOp::Or => match (&left, &right) {
                    (PropType::Bool, PropType::Bool) => Ok(PropType::Bool),
                    _ => Err(mismatch("`&&`/`||` need bools", &left)),
                },
                BinOp::Eq | BinOp::Ne => match (&left, &right) {
                    (PropType::Text, PropType::Text)
                    | (PropType::Bool, PropType::Bool)
                    | (PropType::Int, PropType::Int) => Ok(PropType::Bool),
                    _ => Err(ExprError::Type(format!(
                        "cannot compare {} with {}",
                        left.describe(),
                        right.describe()
                    ))),
                },
                BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => match (&left, &right) {
                    (PropType::Int, PropType::Int) => Ok(PropType::Bool),
                    _ => Err(mismatch("ordering needs ints", &left)),
                },
            }
        }
    }
}

/// Evaluates a checked expression against fixture values. This walks the closed `Expr` tree
/// above; it never executes code, and no input can reach anything but these operators.
pub fn evaluate(expr: &Expr, scope: &Scope<Value>) -> Result<Value, ExprError> {
    let unexpected =
        |what: &str, found: &Value| ExprError::Eval(format!("{what}, found {}", found.type_name()));
    match expr {
        Expr::Literal(value) => Ok(value.clone()),
        Expr::Var(name) => scope
            .get(name)
            .cloned()
            .ok_or_else(|| ExprError::Eval(format!("unknown name `{name}`"))),
        Expr::Field(base, name) => match evaluate(base, scope)? {
            Value::Record(mut fields) => fields
                .remove(name)
                .ok_or_else(|| ExprError::Eval(format!("no field `{name}`"))),
            other => Err(unexpected(&format!("`.{name}` needs a record"), &other)),
        },
        Expr::Index(base, index) => {
            let position = match evaluate(index, scope)? {
                Value::Int(position) => position,
                other => return Err(unexpected("an index must be an int", &other)),
            };
            match evaluate(base, scope)? {
                Value::List(items) => usize::try_from(position)
                    .ok()
                    .and_then(|position| items.into_iter().nth(position))
                    .ok_or_else(|| ExprError::Eval(format!("index {position} is out of range"))),
                other => Err(unexpected("indexing needs a list", &other)),
            }
        }
        Expr::Len(inner) => match evaluate(inner, scope)? {
            Value::List(items) => Ok(Value::Int(i64::try_from(items.len()).unwrap_or(i64::MAX))),
            other => Err(unexpected("len() needs a list", &other)),
        },
        Expr::Not(inner) => match evaluate(inner, scope)? {
            Value::Bool(flag) => Ok(Value::Bool(!flag)),
            other => Err(unexpected("`!` needs a bool", &other)),
        },
        Expr::Binary(op, left, right) => {
            let left = evaluate(left, scope)?;
            // `&&`/`||` short-circuit, so `i < len(xs) && xs[i].ok` is safe.
            match (op, &left) {
                (BinOp::And, Value::Bool(false)) => return Ok(Value::Bool(false)),
                (BinOp::Or, Value::Bool(true)) => return Ok(Value::Bool(true)),
                _ => {}
            }
            let right = evaluate(right, scope)?;
            let result = match op {
                BinOp::Eq => left == right,
                BinOp::Ne => left != right,
                BinOp::And | BinOp::Or => match right {
                    Value::Bool(flag) => flag,
                    other => return Err(unexpected("`&&`/`||` need bools", &other)),
                },
                BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => match (&left, &right) {
                    (Value::Int(a), Value::Int(b)) => match op {
                        BinOp::Lt => a < b,
                        BinOp::Le => a <= b,
                        BinOp::Gt => a > b,
                        _ => a >= b,
                    },
                    _ => return Err(unexpected("ordering needs ints", &left)),
                },
            };
            Ok(Value::Bool(result))
        }
    }
}
