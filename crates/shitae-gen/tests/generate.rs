//! The generator's contract: deterministic, fresh where it is checked in, and refusing what
//! it cannot print rather than printing something that draws differently.

use std::path::PathBuf;

use shitae_doc::style::Color;
use shitae_doc::{Content, Document, Kind, StyleOp};
use shitae_gen::{GenError, generate, generate_fixture_adapter};

const SOURCE: &str = "examples/question_card.shitae";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn question_card() -> Result<Document, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(root().join(SOURCE))?;
    Ok(Document::from_ron(&text)?)
}

#[test]
fn the_checked_in_harness_code_is_what_the_document_generates()
-> Result<(), Box<dyn std::error::Error>> {
    let document = question_card()?;
    let generated = root().join("crates/shitae-equiv/src/generated");
    let view = std::fs::read_to_string(generated.join("question_card.rs"))?;
    let adapter = std::fs::read_to_string(generated.join("question_card_fixtures.rs"))?;
    assert_eq!(
        view,
        generate(&document, SOURCE)?,
        "regenerate with shitae-gen (see scripts/m3-equivalence.sh)"
    );
    assert_eq!(
        adapter,
        generate_fixture_adapter(&document, SOURCE, "super::question_card")?
    );
    Ok(())
}

#[test]
fn the_same_document_prints_the_same_bytes() -> Result<(), Box<dyn std::error::Error>> {
    let document = question_card()?;
    assert_eq!(generate(&document, SOURCE)?, generate(&document, SOURCE)?);
    Ok(())
}

#[test]
fn bindings_print_as_rust_that_cannot_panic() -> Result<(), Box<dyn std::error::Error>> {
    let view = generate(&question_card()?, SOURCE)?;
    // An index goes through `get` and falls back to empty text instead of panicking.
    assert!(view.contains(
        "(|| Some(get(&props.options, props.selected)?.label.clone()))().unwrap_or_default()"
    ));
    assert!(view.contains(".when((i == props.hovered) && (i != props.selected), |this|"));
    assert!(view.contains("let i = i64::try_from(i).unwrap_or(i64::MAX);"));
    assert!(!view.contains("unwrap()") && !view.contains("expect("));
    Ok(())
}

#[test]
fn what_cannot_be_generated_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = question_card()?;
    // A leaf: a component with children is already invalid, before the generator.
    document.root.children[1].kind = Kind::Component {
        name: "agent_ui::OptionRow".to_owned(),
        props: Default::default(),
    };
    assert!(matches!(
        generate(&document, SOURCE),
        Err(GenError::Unsupported { .. })
    ));

    let mut document = question_card()?;
    document
        .root
        .style
        .push(StyleOp::Bg(Color::Theme("no_such_token".to_owned())));
    assert!(
        matches!(generate(&document, SOURCE), Err(GenError::UnknownToken(name)) if name == "no_such_token")
    );

    let mut document = question_card()?;
    document.name = "type".to_owned();
    assert!(matches!(
        generate(&document, SOURCE),
        Err(GenError::Identifier(_))
    ));

    let mut document = question_card()?;
    document.root.when = Some("props.answered".to_owned());
    assert!(matches!(
        generate(&document, SOURCE),
        Err(GenError::Unsupported { .. })
    ));

    let mut document = question_card()?;
    document.root.children[0].kind = Kind::Text(Content::Bind("props.nope".to_owned()));
    assert!(matches!(
        generate(&document, SOURCE),
        Err(GenError::Invalid(_))
    ));
    Ok(())
}
