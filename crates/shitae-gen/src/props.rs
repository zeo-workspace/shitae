//! The props schema as Rust: one struct for the view's props and one per list item or
//! record, plus (for tests and the equivalence harness only) a fixture adapter that builds
//! those structs from a fixture's `Value`.

use shitae_doc::{PropDecl, PropType};

use crate::{GenError, check_identifier, pascal};

/// A struct to print: its name and fields.
struct RustStruct {
    name: String,
    fields: Vec<PropDecl>,
}

/// Every struct the schema needs, the props struct first, nested ones after their parent.
fn structs(view: &str, props: &[PropDecl]) -> Result<Vec<RustStruct>, GenError> {
    let mut out = Vec::new();
    collect(
        &format!("{}Props", pascal(view)),
        &pascal(view),
        props,
        &mut out,
    )?;
    Ok(out)
}

fn collect(
    name: &str,
    prefix: &str,
    fields: &[PropDecl],
    out: &mut Vec<RustStruct>,
) -> Result<(), GenError> {
    out.push(RustStruct {
        name: name.to_owned(),
        fields: fields.to_vec(),
    });
    for field in fields {
        check_identifier(&field.name)?;
        match &field.ty {
            PropType::List(item) => {
                let nested = item_struct(prefix, &field.name);
                collect(&nested, &nested, item, out)?;
            }
            PropType::Record(inner) => {
                let nested = record_struct(prefix, &field.name);
                collect(&nested, &nested, inner, out)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn item_struct(prefix: &str, field: &str) -> String {
    format!("{prefix}{}Item", pascal(field))
}

fn record_struct(prefix: &str, field: &str) -> String {
    format!("{prefix}{}", pascal(field))
}

fn rust_type(prefix: &str, field: &PropDecl) -> String {
    match &field.ty {
        PropType::Text => "SharedString".to_owned(),
        PropType::Bool => "bool".to_owned(),
        PropType::Int => "i64".to_owned(),
        PropType::Handler => "Option<ClickHandler>".to_owned(),
        PropType::List(_) => format!("Vec<{}>", item_struct(prefix, &field.name)),
        PropType::Record(_) => record_struct(prefix, &field.name),
    }
}

/// The structs, as Rust source.
pub fn print_structs(view: &str, props: &[PropDecl]) -> Result<String, GenError> {
    let mut out = String::new();
    for rust_struct in structs(view, props)? {
        let prefix = rust_struct.name.trim_end_matches("Props");
        out.push_str("#[derive(Clone)]\n");
        out.push_str(&format!("pub struct {} {{\n", rust_struct.name));
        for field in &rust_struct.fields {
            out.push_str(&format!(
                "    pub {}: {},\n",
                field.name,
                rust_type(prefix, field)
            ));
        }
        out.push_str("}\n\n");
    }
    Ok(out)
}

/// Whether any prop, at any depth, is a handler (the module then needs `ClickHandler`).
pub fn has_handler(props: &[PropDecl]) -> bool {
    props.iter().any(|prop| match &prop.ty {
        PropType::Handler => true,
        PropType::List(inner) | PropType::Record(inner) => has_handler(inner),
        _ => false,
    })
}

/// A module that builds the props from a fixture `Value`: `props_from_value`. Handlers are
/// always `None` — nothing runs in a fixture.
pub fn print_fixture_adapter(
    view: &str,
    props: &[PropDecl],
    view_module: &str,
    header: &str,
) -> Result<String, GenError> {
    let mut out = format!(
        "{header}\
         //! Builds `{}Props` from a fixture `Value`, for tests and the equivalence harness.\n\n\
         use shitae_doc::Value;\n\n\
         use {view_module}::*;\n\n",
        pascal(view)
    );
    let all = structs(view, props)?;
    for (position, rust_struct) in all.iter().enumerate() {
        let prefix = rust_struct.name.trim_end_matches("Props");
        let function = if position == 0 {
            "pub fn props_from_value".to_owned()
        } else {
            format!("fn {}", snake_of(&rust_struct.name))
        };
        out.push_str(&format!(
            "{function}(value: &Value) -> Option<{}> {{\n    Some({} {{\n",
            rust_struct.name, rust_struct.name
        ));
        for field in &rust_struct.fields {
            let name = &field.name;
            let read = match &field.ty {
                PropType::Text => format!("text(field(value, {name:?})?)?"),
                PropType::Bool => format!("flag(field(value, {name:?})?)?"),
                PropType::Int => format!("int(field(value, {name:?})?)?"),
                PropType::Handler => "None".to_owned(),
                PropType::List(_) => format!(
                    "list(field(value, {name:?})?)?\n            .iter()\n            .map({})\n            .collect::<Option<Vec<_>>>()?",
                    snake_of(&item_struct(prefix, name))
                ),
                PropType::Record(_) => format!(
                    "{}(field(value, {name:?})?)?",
                    snake_of(&record_struct(prefix, name))
                ),
            };
            out.push_str(&format!("        {name}: {read},\n"));
        }
        out.push_str("    })\n}\n\n");
    }
    out.push_str(READERS);
    Ok(out)
}

/// `QuestionCardOptionsItem` → `question_card_options_item`.
fn snake_of(name: &str) -> String {
    let mut out = String::new();
    for (position, character) in name.chars().enumerate() {
        if character.is_ascii_uppercase() {
            if position > 0 {
                out.push('_');
            }
            out.push(character.to_ascii_lowercase());
        } else {
            out.push(character);
        }
    }
    out
}

const READERS: &str = "\
#[allow(dead_code)]
fn field<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    match value {
        Value::Record(fields) => fields.get(name),
        _ => None,
    }
}

#[allow(dead_code)]
fn text(value: &Value) -> Option<gpui::SharedString> {
    match value {
        Value::Text(text) => Some(text.clone().into()),
        _ => None,
    }
}

#[allow(dead_code)]
fn flag(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(flag) => Some(*flag),
        _ => None,
    }
}

#[allow(dead_code)]
fn int(value: &Value) -> Option<i64> {
    match value {
        Value::Int(number) => Some(*number),
        _ => None,
    }
}

#[allow(dead_code)]
fn list(value: &Value) -> Option<&[Value]> {
    match value {
        Value::List(items) => Some(items),
        _ => None,
    }
}
";
