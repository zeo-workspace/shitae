//! Margins, limits and scrolling in the generated code (`examples/message_list.shitae`).

use std::path::PathBuf;

use shitae_doc::{Document, StyleOp};
use shitae_gen::{GenError, generate, generate_fixture_adapter, generate_zed};

const SOURCE: &str = "examples/message_list.shitae";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn message_list() -> Result<Document, Box<dyn std::error::Error>> {
    Ok(Document::from_ron(&std::fs::read_to_string(
        root().join(SOURCE),
    )?)?)
}

#[test]
fn the_checked_in_harness_code_is_what_the_document_generates()
-> Result<(), Box<dyn std::error::Error>> {
    let document = message_list()?;
    let generated = root().join("crates/shitae-equiv/src/generated");
    assert_eq!(
        std::fs::read_to_string(generated.join("message_list.rs"))?,
        generate(&document, SOURCE)?,
        "regenerate with shitae-gen (see scripts/m3-equivalence.sh)"
    );
    assert_eq!(
        std::fs::read_to_string(generated.join("message_list_fixtures.rs"))?,
        generate_fixture_adapter(&document, SOURCE, "super::message_list")?
    );
    Ok(())
}

/// The scroll calls exist only on an element that already has its id.
#[test]
fn a_scrolling_node_gets_one_id_before_it_scrolls() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = message_list()?;
    document.root.children[1].hover = vec![StyleOp::FlexNone];
    for view in [
        generate(&document, SOURCE)?,
        generate_zed(&document, SOURCE)?,
    ] {
        assert_eq!(view.matches(".id(\"ml-list\")").count(), 1);
        let id = view.find(".id(\"ml-list\")");
        assert!(id.is_some() && id < view.find(".overflow_y_scroll()"));
        assert!(view.contains(".overflow_x_scroll()") && view.contains(".max_h(px(150.0))"));
    }
    Ok(())
}

#[test]
fn a_scroll_only_in_a_variant_still_gets_the_id() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = message_list()?;
    let list = &mut document.root.children[1];
    list.style.retain(|op| !op.scrolls());
    list.variants[0].style.push(StyleOp::ScrollY);
    let view = generate(&document, SOURCE)?;
    assert!(view.contains(".id(\"ml-list\")"));
    Ok(())
}

#[test]
fn a_scroll_where_it_cannot_work_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = message_list()?;
    document.root.style.push(StyleOp::ScrollY);
    assert!(matches!(
        generate(&document, SOURCE),
        Err(GenError::Unsupported { .. })
    ));
    let mut document = message_list()?;
    document.root.children[0].hover = vec![StyleOp::ScrollY];
    assert!(matches!(
        generate(&document, SOURCE),
        Err(GenError::Invalid(_))
    ));
    Ok(())
}
