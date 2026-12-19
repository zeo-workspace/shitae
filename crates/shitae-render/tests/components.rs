//! Component nodes: arguments evaluated in the node's scope reach the registered function;
//! its refusal becomes a drawing problem; an unregistered name draws the placeholder.

use std::cell::RefCell;

use gpui::{IntoElement, ParentElement, div};
use shitae_doc::{Document, PropType, Value, check_document};
use shitae_render::{ComponentRegistry, DesignHooks, ShitaeTheme, render_document_with};

const DOCUMENT: &str = r#"(
    shitae: 1,
    name: "rows",
    props: [
        (name: "options", ty: List([(name: "label", ty: Text)])),
        (name: "selected", ty: Int),
    ],
    root: (
        id: "root",
        name: "Rows",
        kind: Column,
        children: [
            (
                id: "row",
                name: "row",
                kind: Component(name: "option_row", props: {
                    "label": "option.label",
                    "selected": "i == props.selected",
                }),
                repeat: Some((over: "props.options", item: "option", index: Some("i"))),
            ),
        ],
    ),
)"#;

thread_local! {
    static SEEN: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

fn option_row(arguments: Value) -> Result<gpui::AnyElement, String> {
    SEEN.with(|seen| seen.borrow_mut().push(arguments));
    Ok(div().child("row").into_any_element())
}

fn refusing_row(_: Value) -> Result<gpui::AnyElement, String> {
    Err("argument `label` needs text".to_owned())
}

fn props() -> Value {
    let option =
        |label: &str| Value::Record([("label".to_owned(), Value::Text(label.to_owned()))].into());
    Value::Record(
        [
            (
                "options".to_owned(),
                Value::List(vec![option("a"), option("b")]),
            ),
            ("selected".to_owned(), Value::Int(1)),
        ]
        .into(),
    )
}

fn hooks(draw: shitae_render::ComponentFn) -> DesignHooks {
    let mut components = ComponentRegistry::default();
    components.register(
        "option_row",
        draw,
        &[("label", PropType::Text), ("selected", PropType::Bool)],
    );
    DesignHooks {
        components,
        ..DesignHooks::default()
    }
}

#[test]
fn a_component_gets_its_arguments_from_the_scope() {
    let document = Document::from_ron(DOCUMENT).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(check_document(&document), Vec::new());
    let view = render_document_with(&document, props(), &ShitaeTheme::dark(), &hooks(option_row));
    assert_eq!(view.problems, Vec::<String>::new());
    let seen = SEEN.with(|seen| seen.borrow().clone());
    let row = |label: &str, selected: bool| {
        Value::Record(
            [
                ("label".to_owned(), Value::Text(label.to_owned())),
                ("selected".to_owned(), Value::Bool(selected)),
            ]
            .into(),
        )
    };
    assert_eq!(seen, vec![row("a", false), row("b", true)]);
}

#[test]
fn a_refused_argument_is_a_drawing_problem() {
    let document = Document::from_ron(DOCUMENT).unwrap_or_else(|error| panic!("{error}"));
    let view = render_document_with(
        &document,
        props(),
        &ShitaeTheme::dark(),
        &hooks(refusing_row),
    );
    // Both rows refuse with the same words; the repeat's duplicate is reported once.
    assert_eq!(view.problems.len(), 1, "{:?}", view.problems);
    assert!(view.problems[0].contains("component `option_row`: argument `label` needs text"));
}

#[test]
fn an_unknown_argument_expression_is_a_check_error() {
    let broken = DOCUMENT.replace("option.label", "option.title");
    let document = Document::from_ron(&broken).unwrap_or_else(|error| panic!("{error}"));
    let diagnostics = check_document(&document);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(
        diagnostics[0]
            .message
            .contains("component argument `label`")
    );
}
