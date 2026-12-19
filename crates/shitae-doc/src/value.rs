//! Runtime values (what a fixture holds and an expression yields) and their types (what the
//! props schema declares and the checker infers).

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{SerializeMap, SerializeSeq, Serializer};
use serde::{Deserialize, Serialize};

/// A value bound into a view: fixtures are written as RON and read into this.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Bool(bool),
    Int(i64),
    List(Vec<Value>),
    Record(BTreeMap<String, Value>),
    /// What a handler prop holds in a fixture: nothing runs in the designer.
    Unit,
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Text(_) => "text",
            Value::Bool(_) => "bool",
            Value::Int(_) => "int",
            Value::List(_) => "list",
            Value::Record(_) => "record",
            Value::Unit => "unit",
        }
    }
}

/// The type of a prop or an expression.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PropType {
    Text,
    Bool,
    Int,
    /// A click or other event handler; generated as a closure field, a no-op in fixtures.
    Handler,
    /// A list of records with these fields.
    List(Vec<PropDecl>),
    /// A single record (used by the checker for list items and for `props` itself).
    Record(Vec<PropDecl>),
}

impl PropType {
    pub fn describe(&self) -> String {
        match self {
            PropType::Text => "text".into(),
            PropType::Bool => "bool".into(),
            PropType::Int => "int".into(),
            PropType::Handler => "handler".into(),
            PropType::List(_) => "list".into(),
            PropType::Record(_) => "record".into(),
        }
    }

    /// Whether `value` fits this type, recursively; handlers accept `Unit` only.
    pub fn accepts(&self, value: &Value) -> bool {
        match (self, value) {
            (PropType::Text, Value::Text(_))
            | (PropType::Bool, Value::Bool(_))
            | (PropType::Int, Value::Int(_))
            | (PropType::Handler, Value::Unit) => true,
            (PropType::List(fields), Value::List(items)) => items
                .iter()
                .all(|item| PropType::Record(fields.clone()).accepts(item)),
            (PropType::Record(fields), Value::Record(map)) => fields.iter().all(|field| {
                map.get(&field.name)
                    .is_some_and(|value| field.ty.accepts(value))
                    || field.ty == PropType::Handler
            }),
            _ => false,
        }
    }
}

/// One declared prop (or record field): a name and a type.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PropDecl {
    pub name: String,
    pub ty: PropType,
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Value::Text(text) => serializer.serialize_str(text),
            Value::Bool(flag) => serializer.serialize_bool(*flag),
            Value::Int(number) => serializer.serialize_i64(*number),
            Value::Unit => serializer.serialize_unit(),
            Value::List(items) => {
                let mut seq = serializer.serialize_seq(Some(items.len()))?;
                for item in items {
                    seq.serialize_element(item)?;
                }
                seq.end()
            }
            Value::Record(fields) => {
                let mut map = serializer.serialize_map(Some(fields.len()))?;
                for (key, value) in fields {
                    map.serialize_entry(key, value)?;
                }
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ValueVisitor)
    }
}

struct ValueVisitor;

impl<'de> Visitor<'de> for ValueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a string, bool, integer, list, record or ()")
    }

    fn visit_bool<E: de::Error>(self, flag: bool) -> Result<Value, E> {
        Ok(Value::Bool(flag))
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<Value, E> {
        Ok(Value::Int(number))
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<Value, E> {
        i64::try_from(number)
            .map(Value::Int)
            .map_err(|_| E::custom(format!("integer {number} is out of range")))
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Value, E> {
        Ok(Value::Text(text.to_owned()))
    }

    fn visit_string<E: de::Error>(self, text: String) -> Result<Value, E> {
        Ok(Value::Text(text))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Unit)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Value::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut fields = BTreeMap::new();
        while let Some((key, value)) = map.next_entry::<String, Value>()? {
            fields.insert(key, value);
        }
        Ok(Value::Record(fields))
    }
}
