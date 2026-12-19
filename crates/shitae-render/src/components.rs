//! Rust components, as the project launcher hands them to the renderer. A standalone Shitae
//! has none and draws each component node as a placeholder.
//!
//! Every call goes through Subsecond's jump table when built with `hot-reload`: the launcher
//! registers plain function pointers at start, and a stored pointer keeps calling the code
//! it was taken from, so an edit to the component would redraw unchanged
//! (docs/spikes/M5-CROSS-CRATE.md, run 2-direct).

use std::collections::BTreeMap;

use gpui::AnyElement;
use shitae_doc::{PropType, Value};

/// Draws one component from its arguments (a record, one entry per argument name). An
/// argument that is missing or of the wrong type is an `Err`, drawn as a problem box.
pub type ComponentFn = fn(Value) -> Result<AnyElement, String>;

/// One registered component: how to draw it and the arguments it takes, by name and type
/// (`PropType::Text`, `Bool` or `Int`), in the Rust signature's order.
#[derive(Clone)]
struct Registered {
    draw: ComponentFn,
    arguments: Vec<(String, PropType)>,
}

#[derive(Default, Clone)]
pub struct ComponentRegistry {
    entries: BTreeMap<String, Registered>,
}

impl ComponentRegistry {
    pub fn register(&mut self, name: &str, draw: ComponentFn, arguments: &[(&str, PropType)]) {
        let arguments = arguments
            .iter()
            .map(|(argument, ty)| ((*argument).to_owned(), ty.clone()))
            .collect();
        self.entries
            .insert(name.to_owned(), Registered { draw, arguments });
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The arguments `name` takes, in signature order; `None` when it is not registered.
    pub fn arguments(&self, name: &str) -> Option<&[(String, PropType)]> {
        self.entries
            .get(name)
            .map(|entry| entry.arguments.as_slice())
    }

    /// `None` when no component of that name is registered.
    pub fn draw(&self, name: &str, arguments: Value) -> Option<Result<AnyElement, String>> {
        let draw = self.entries.get(name)?.draw;
        Some(call(draw, arguments))
    }
}

#[cfg(feature = "hot-reload")]
fn call(draw: ComponentFn, arguments: Value) -> Result<AnyElement, String> {
    subsecond::HotFn::current(draw).call((arguments,))
}

#[cfg(not(feature = "hot-reload"))]
fn call(draw: ComponentFn, arguments: Value) -> Result<AnyElement, String> {
    draw(arguments)
}

/// A Rust type a component argument can have; the launcher's adapters convert each one from
/// the evaluated document value. Text, bool and int are what the expression language has.
pub trait ComponentArgument: Sized {
    fn from_value(value: Value) -> Option<Self>;
    /// For the refusal message: what the argument needed.
    const DESCRIBE: &'static str;
}

impl ComponentArgument for gpui::SharedString {
    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Text(text) => Some(text.into()),
            _ => None,
        }
    }
    const DESCRIBE: &'static str = "text";
}

impl ComponentArgument for String {
    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }
    const DESCRIBE: &'static str = "text";
}

impl ComponentArgument for bool {
    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Bool(flag) => Some(flag),
            _ => None,
        }
    }
    const DESCRIBE: &'static str = "bool";
}

impl ComponentArgument for i64 {
    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Int(number) => Some(number),
            _ => None,
        }
    }
    const DESCRIBE: &'static str = "int";
}

/// Takes the argument `name` out of a component's argument record, converted to `T`. Called
/// by the code `shitae launch` generates, once per argument.
pub fn take_argument<T: ComponentArgument>(arguments: &mut Value, name: &str) -> Result<T, String> {
    let Value::Record(fields) = arguments else {
        return Err("the arguments are not a record".to_owned());
    };
    let value = fields
        .remove(name)
        .ok_or_else(|| format!("argument `{name}` is not set in the document"))?;
    let found = value.type_name();
    T::from_value(value)
        .ok_or_else(|| format!("argument `{name}` needs {}, found {found}", T::DESCRIBE))
}
