//! The document model against the M1 example and hand-made broken cases.

use std::path::PathBuf;

use shitae_doc::expr::{self, Scope};
use shitae_doc::{Document, FixtureSet, PropDecl, PropType, Value, check_document};

fn example(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn question_card() -> Document {
    Document::from_ron(&example("question_card.shitae")).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn the_example_document_is_valid() {
    let diagnostics = check_document(&question_card());
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn every_example_fixture_fits_the_schema() {
    let document = question_card();
    let set = FixtureSet::from_ron(&example("question_card.fixtures.ron"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(set.fixtures.len(), 6);
    for fixture in &set.fixtures {
        let problems = fixture.mismatches(&document.props);
        assert!(problems.is_empty(), "{problems:#?}");
    }
}

#[test]
fn printing_is_canonical_and_round_trips() {
    let document = question_card();
    let first = document.to_ron().unwrap_or_else(|error| panic!("{error}"));
    let reparsed = Document::from_ron(&first).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(reparsed, document, "printing lost information");
    let second = reparsed.to_ron().unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(first, second, "printing is not byte-stable");
}

#[test]
fn a_newer_format_is_refused() {
    let text = example("question_card.shitae").replacen("shitae: 1", "shitae: 99", 1);
    assert!(Document::from_ron(&text).is_err());
}

#[test]
fn duplicate_ids_and_bad_types_are_reported() {
    let text = example("question_card.shitae")
        .replacen("id: \"qc-kicker\"", "id: \"qc-header\"", 1)
        .replacen("Bind(\"props.title\")", "Bind(\"props.answered\")", 1)
        .replacen(
            "when: Some(\"o.recommended\")",
            "when: Some(\"o.label\")",
            1,
        );
    let document = Document::from_ron(&text).unwrap_or_else(|error| panic!("{error}"));
    let messages: Vec<String> = check_document(&document)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(messages.len(), 3, "{messages:#?}");
    assert!(messages[0].contains("duplicate id"), "{messages:#?}");
    assert!(
        messages
            .iter()
            .any(|m| m.contains("needs text or int, found bool")),
        "{messages:#?}"
    );
    assert!(
        messages
            .iter()
            .any(|m| m.contains("needs bool, found text")),
        "{messages:#?}"
    );
}

#[test]
fn a_loop_variable_is_unknown_outside_its_repeat() {
    let text = example("question_card.shitae").replacen(
        "Bind(\"props.options[props.selected].label\")",
        "Bind(\"o.label\")",
        1,
    );
    let document = Document::from_ron(&text).unwrap_or_else(|error| panic!("{error}"));
    let messages: Vec<String> = check_document(&document)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(messages.len(), 1, "{messages:#?}");
    assert!(messages[0].contains("unknown name `o`"), "{messages:#?}");
}

#[test]
fn expressions_parse_check_and_evaluate() {
    let schema = vec![
        PropDecl {
            name: "n".into(),
            ty: PropType::Int,
        },
        PropDecl {
            name: "items".into(),
            ty: PropType::List(vec![PropDecl {
                name: "ok".into(),
                ty: PropType::Bool,
            }]),
        },
    ];
    let mut types = Scope::new();
    types.push("props", PropType::Record(schema));
    let mut values = Scope::new();
    let item = |ok| Value::Record([("ok".to_owned(), Value::Bool(ok))].into());
    values.push(
        "props",
        Value::Record(
            [
                ("n".to_owned(), Value::Int(1)),
                (
                    "items".to_owned(),
                    Value::List(vec![item(false), item(true)]),
                ),
            ]
            .into(),
        ),
    );
    let cases = [
        ("props.n == 1", Value::Bool(true)),
        (
            "!(props.n > 1) && props.items[props.n].ok",
            Value::Bool(true),
        ),
        ("len(props.items)", Value::Int(2)),
        // Short-circuit: the out-of-range index on the right is never evaluated.
        ("props.n > 5 && props.items[9].ok", Value::Bool(false)),
        ("props.n != 1 || \"a\" == \"a\"", Value::Bool(true)),
    ];
    for (source, expected) in cases {
        let parsed = expr::parse(source).unwrap_or_else(|error| panic!("{error}"));
        expr::check(&parsed, &types).unwrap_or_else(|error| panic!("{source}: {error}"));
        assert_eq!(
            expr::evaluate(&parsed, &values).ok(),
            Some(expected),
            "{source}"
        );
    }
    for (source, fragment) in [
        ("props.n == \"1\"", "cannot compare int with text"),
        ("props.items.ok", "needs a record"),
        ("props.missing", "no field `missing`"),
        ("!props.n", "`!` needs a bool"),
    ] {
        let parsed = expr::parse(source).unwrap_or_else(|error| panic!("{error}"));
        let error = expr::check(&parsed, &types)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(error.contains(fragment), "{source}: {error}");
    }
    for source in ["props.", "props.n ==", "(props.n", "\"open", "props.n # 1"] {
        assert!(expr::parse(source).is_err(), "{source} should not parse");
    }
}

#[test]
fn the_m5_example_with_a_rust_component_is_valid_and_round_trips() {
    let text = example("question-card-project/question_card.shitae");
    let document = Document::from_ron(&text).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(check_document(&document), Vec::new());
    let printed = document.to_ron().unwrap_or_else(|error| panic!("{error}"));
    let reread = Document::from_ron(&printed).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(reread, document);
}

#[test]
fn component_arguments_are_offered_by_type_and_count_as_reads() {
    use shitae_doc::{
        BindingRole, EditCommand, Kind, apply_command, argument_role, binding_candidates,
        unused_props,
    };
    let document = Document::from_ron(&example("question-card-project/question_card.shitae"))
        .unwrap_or_else(|error| panic!("{error}"));
    // A `SharedString` argument takes text only: an int converts in a text node, not here.
    let role = argument_role(&PropType::Text).unwrap_or_else(|| panic!("text has a role"));
    let text = binding_candidates(&document, "qc-option", role);
    assert!(text.contains(&"o.label".to_owned()), "{text:?}");
    assert!(!text.contains(&"i".to_owned()), "{text:?}");
    assert_eq!(argument_role(&PropType::Bool), Some(BindingRole::Condition));
    let ints = binding_candidates(&document, "qc-option", BindingRole::Int);
    assert!(ints.contains(&"i".to_owned()) && ints.contains(&"props.selected".to_owned()));
    assert!(!ints.contains(&"o.label".to_owned()), "{ints:?}");

    // A prop read only by a component argument is in use, and cannot be removed.
    let added = apply_command(
        &document,
        &EditCommand::AddProp {
            prop: PropDecl {
                name: "note".to_owned(),
                ty: PropType::Text,
            },
        },
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(unused_props(&added).contains(&"note".to_owned()));
    let Some(option) = added
        .nodes()
        .into_iter()
        .find(|node| node.id == "qc-option")
    else {
        panic!("no qc-option");
    };
    let Kind::Component { name, props } = &option.kind else {
        panic!("qc-option is not a component");
    };
    let mut props = props.clone();
    props.insert("label".to_owned(), "props.note".to_owned());
    let bound = apply_command(
        &added,
        &EditCommand::SetKind {
            node: "qc-option".to_owned(),
            kind: Kind::Component {
                name: name.clone(),
                props,
            },
        },
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(!unused_props(&bound).contains(&"note".to_owned()));
    assert!(
        apply_command(
            &bound,
            &EditCommand::RemoveProp {
                name: "note".to_owned()
            }
        )
        .is_err()
    );
}
