//! Component nodes: printed as a call into the crate that defines them, arguments in
//! signature order and converted to the function's types; refused when a call would not
//! compile or would draw something else than the designer.

use std::path::PathBuf;

use shitae_doc::Document;
use shitae_gen::{ComponentCrate, GenError, generate, generate_fixture_adapter, generate_with};
use shitae_launch::scan::{ArgumentType, FoundComponent};

const SOURCE: &str = "examples/question-card-project/question_card.shitae";
const ARGUMENTS: &str = r#""label": "o.label",
                            "recommended": "o.recommended",
                            "selected": "i == props.selected","#;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn text() -> Result<String, Box<dyn std::error::Error>> {
    Ok(std::fs::read_to_string(root().join(SOURCE))?)
}

/// The example with the component's arguments replaced by `arguments`.
fn with_arguments(arguments: &str) -> Result<Document, Box<dyn std::error::Error>> {
    let text = text()?;
    assert!(text.contains(ARGUMENTS), "the example's arguments moved");
    Ok(Document::from_ron(&text.replace(ARGUMENTS, arguments))?)
}

fn example_crate() -> Result<ComponentCrate, GenError> {
    ComponentCrate::scan(&root().join("examples/question-card-project/components"))
}

#[test]
fn the_checked_in_component_harness_code_is_what_the_document_generates()
-> Result<(), Box<dyn std::error::Error>> {
    let document = Document::from_ron(&text()?)?;
    let components = example_crate()?;
    let generated = root().join("crates/shitae-equiv/src/generated");
    assert_eq!(
        std::fs::read_to_string(generated.join("question_card_project.rs"))?,
        generate_with(&document, SOURCE, Some(&components))?,
        "regenerate with shitae-gen --components (see scripts/m3-equivalence.sh)"
    );
    assert_eq!(
        std::fs::read_to_string(generated.join("question_card_project_fixtures.rs"))?,
        generate_fixture_adapter(&document, SOURCE, "super::question_card_project")?
    );
    Ok(())
}

#[test]
fn a_component_is_called_with_its_arguments_in_signature_order()
-> Result<(), Box<dyn std::error::Error>> {
    // The document's map is sorted by name; the call follows the Rust signature.
    let document = with_arguments(
        r#""selected": "i == props.selected", "recommended": "o.recommended", "label": "o.label","#,
    )?;
    let view = generate_with(&document, SOURCE, Some(&example_crate()?))?;
    assert!(view.contains(
        ".child(question_card_components::option_row::option_row(o.label.clone(), o.recommended, i == props.selected))"
    ));
    Ok(())
}

#[test]
fn arguments_convert_to_the_function_types() -> Result<(), Box<dyn std::error::Error>> {
    let components = ComponentCrate {
        ident: "kit".to_owned(),
        components: vec![FoundComponent {
            name: "option_row".to_owned(),
            module_path: vec!["rows".to_owned()],
            arguments: vec![
                ("label".to_owned(), ArgumentType::SharedString),
                ("recommended".to_owned(), ArgumentType::String),
                ("selected".to_owned(), ArgumentType::Int),
            ],
            file: PathBuf::from("rows.rs"),
        }],
    };
    let document = with_arguments(
        r#""label": "\"literal\"",
                            "recommended": "props.options[props.selected].label",
                            "selected": "props.options[i].label == o.label",
                            "#,
    );
    // An int argument filled from a bool is refused, not printed for rustc to reject.
    let refused = generate_with(&document?, SOURCE, Some(&components));
    assert!(
        matches!(&refused, Err(GenError::Unsupported { what, .. }) if what.contains("`selected`") && what.contains("takes i64")),
        "{refused:?}"
    );
    let document = with_arguments(
        r#""label": "\"literal\"",
                            "recommended": "props.options[props.selected].label",
                            "selected": "props.selected","#,
    )?;
    let view = generate_with(&document, SOURCE, Some(&components))?;
    assert!(
        view.contains(
            "kit::rows::option_row(SharedString::from(\"literal\"), (|| Some(get(&props.options, props.selected)?.label.to_string()))().unwrap_or_default(), props.selected)"
        ),
        "{view}"
    );
    Ok(())
}

#[test]
fn a_call_that_would_not_compile_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let components = example_crate()?;
    let refusal = |document: &Document| match generate_with(document, SOURCE, Some(&components)) {
        Err(GenError::Unsupported { what, .. }) => what,
        other => panic!("expected a refusal, got {other:?}"),
    };
    let unset = with_arguments(
        r#""label": "o.label",
                            "selected": "i == props.selected","#,
    )?;
    assert!(refusal(&unset).contains("argument `recommended` not set"));
    let extra = with_arguments(&format!(r#"{ARGUMENTS} "tone": "o.label","#))?;
    assert!(refusal(&extra).contains("argument `tone`, which `option_row` does not take"));
    let wrong = with_arguments(
        r#""label": "i",
                            "recommended": "o.recommended",
                            "selected": "i == props.selected","#,
    )?;
    assert!(refusal(&wrong).contains("`i` is int"));
    let unknown = Document::from_ron(&text()?.replace(
        r#"Component(name: "option_row""#,
        r#"Component(name: "option_tile""#,
    ))?;
    assert!(refusal(&unknown).contains("no #[shitae_component::component] fn"));
    // Without the crate there is nothing to call.
    let without = generate(&Document::from_ron(&text()?)?, SOURCE);
    assert!(
        matches!(&without, Err(GenError::Unsupported { what, .. }) if what.contains("--components")),
        "{without:?}"
    );
    Ok(())
}
