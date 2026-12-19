//! Fixtures: named sets of sample props, one per state a view must be seen in. They live
//! beside the document as `<view>.fixtures.ron`, written by hand or in Shitae.

use serde::{Deserialize, Serialize};

use crate::comments::carry_comments;
use crate::edit::EditCommand;
use crate::value::{PropDecl, PropType, Value};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FixtureSet {
    pub fixtures: Vec<Fixture>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub name: String,
    /// A record with one entry per declared prop; handlers may be left out.
    pub props: Value,
}

#[derive(Debug, thiserror::Error)]
pub enum FixtureError {
    #[error("cannot parse the fixtures: {0}")]
    Parse(String),
    #[error("cannot print the fixtures: {0}")]
    Print(String),
}

impl FixtureSet {
    /// What a design without a fixtures file is drawn with: one example, no values.
    pub const STARTER: &str =
        "(\n    fixtures: [\n        (name: \"default\", props: {}),\n    ],\n)\n";

    pub fn from_ron(text: &str) -> Result<FixtureSet, FixtureError> {
        ron::from_str(text).map_err(|error| FixtureError::Parse(error.to_string()))
    }

    pub fn to_ron(&self) -> Result<String, FixtureError> {
        let config = ron::ser::PrettyConfig::new()
            .indentor("    ")
            .struct_names(false)
            .separate_tuple_members(false)
            .enumerate_arrays(false);
        let mut text = ron::ser::to_string_pretty(self, config)
            .map_err(|error| FixtureError::Print(error.to_string()))?;
        text.push('\n');
        Ok(text)
    }

    /// The canonical text with the comments of `source`; see `Document::to_ron_keeping`.
    pub fn to_ron_keeping(&self, source: &str) -> Result<String, FixtureError> {
        let printed = self.to_ron()?;
        let carried = carry_comments(source, &printed);
        match FixtureSet::from_ron(&carried) {
            Ok(reread) if reread == *self => Ok(carried),
            _ => Ok(printed),
        }
    }

    /// Keeps every fixture in step with a props edit the document accepted: an added prop
    /// gets its type's empty value, a renamed one keeps its values under the new name, a
    /// removed one loses them. Without this each fixture would report the prop as missing or
    /// unknown until edited by hand. Other commands leave the fixtures alone.
    pub fn follow_prop_edit(&mut self, command: &EditCommand) {
        for fixture in &mut self.fixtures {
            let Value::Record(values) = &mut fixture.props else {
                continue;
            };
            match command {
                EditCommand::AddProp { prop } if prop.ty != PropType::Handler => {
                    values
                        .entry(prop.name.clone())
                        .or_insert_with(|| empty_value(&prop.ty));
                }
                EditCommand::RemoveProp { name } => {
                    values.remove(name);
                }
                EditCommand::RenameProp { from, to } => {
                    if let Some(value) = values.remove(from) {
                        values.insert(to.clone(), value);
                    }
                }
                _ => {}
            }
        }
    }
}

impl Fixture {
    /// Problems with this fixture against the props schema; empty means it fits.
    pub fn mismatches(&self, schema: &[PropDecl]) -> Vec<String> {
        let Value::Record(values) = &self.props else {
            return vec![format!(
                "fixture `{}`: props must be a record, found {}",
                self.name,
                self.props.type_name()
            )];
        };
        let mut problems = Vec::new();
        for decl in schema {
            match values.get(&decl.name) {
                None if decl.ty == PropType::Handler => {}
                None => problems.push(format!(
                    "fixture `{}`: missing prop `{}`",
                    self.name, decl.name
                )),
                Some(value) if !decl.ty.accepts(value) => problems.push(format!(
                    "fixture `{}`: prop `{}` needs {}, found {}",
                    self.name,
                    decl.name,
                    decl.ty.describe(),
                    value.type_name()
                )),
                Some(_) => {}
            }
        }
        for name in values.keys() {
            if !schema.iter().any(|decl| &decl.name == name) {
                problems.push(format!("fixture `{}`: unknown prop `{name}`", self.name));
            }
        }
        problems
    }

    /// The props as the renderer binds them. A prop the fixture left out gets its type's
    /// empty value (handlers `()`), so a prop added in the designer draws at once;
    /// `mismatches` still reports it until the fixture gives it a value.
    pub fn bound_props(&self, schema: &[PropDecl]) -> Value {
        let mut props = match &self.props {
            Value::Record(values) => values.clone(),
            _ => Default::default(),
        };
        for decl in schema {
            props
                .entry(decl.name.clone())
                .or_insert_with(|| empty_value(&decl.ty));
        }
        Value::Record(props)
    }
}

fn empty_value(ty: &PropType) -> Value {
    match ty {
        PropType::Text => Value::Text(String::new()),
        PropType::Bool => Value::Bool(false),
        PropType::Int => Value::Int(0),
        PropType::Handler => Value::Unit,
        PropType::List(_) => Value::List(Vec::new()),
        PropType::Record(fields) => Value::Record(
            fields
                .iter()
                .map(|field| (field.name.clone(), empty_value(&field.ty)))
                .collect(),
        ),
    }
}
