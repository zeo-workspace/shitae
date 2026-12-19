//! The Zed target: the Context Usage card's checked-in code, and what the generator refuses
//! because it would not compile, or would draw something else than the canvas.

use std::path::PathBuf;

use shitae_doc::Document;
use shitae_gen::{GenError, generate, generate_fixture_adapter, generate_zed};

const SOURCE: &str = "kit-zed/examples/context_usage.shitae";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A view with a list `rows` of `(name: Text, share: Int)` and these nodes under its root.
fn view(children: &str) -> Result<Document, Box<dyn std::error::Error>> {
    Ok(Document::from_ron(&format!(
        r#"(shitae: 1, name: "card",
            props: [
                (name: "rows", ty: List([(name: "name", ty: Text), (name: "share", ty: Int)])),
                (name: "size", ty: Text),
            ],
            root: (id: "root", name: "Root", kind: Column, children: [{children}]))"#
    ))?)
}

fn control(name: &str, props: &str) -> Result<Document, Box<dyn std::error::Error>> {
    view(&format!(
        r#"(id: "c", name: "c", kind: Component(name: "{name}", props: {{{props}}}))"#
    ))
}

fn refusal(document: &Document) -> String {
    match generate_zed(document, "card.shitae") {
        Ok(_) => "generated".to_owned(),
        Err(error) => error.to_string(),
    }
}

#[test]
fn the_checked_in_card_is_what_its_document_generates() -> Result<(), Box<dyn std::error::Error>> {
    let document = Document::from_ron(&std::fs::read_to_string(root().join(SOURCE))?)?;
    let generated = root().join("kit-zed/app/src/generated");
    let view = generate_zed(&document, SOURCE)?;
    assert_eq!(
        std::fs::read_to_string(generated.join("context_usage.rs"))?,
        view,
        "regenerate with shitae-gen --kit zed"
    );
    assert_eq!(
        std::fs::read_to_string(generated.join("context_usage_fixtures.rs"))?,
        generate_fixture_adapter(&document, SOURCE, "super::context_usage")?
    );
    // A Zeo patch carries this file: it may not need a crate Zeo does not have.
    assert!(!view.contains("shitae_"), "{view}");
    Ok(())
}

#[test]
fn a_size_read_from_data_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let message = refusal(&control(
        "label",
        r#""text": "\"Hi\"", "size": "props.size""#,
    )?);
    assert!(message.contains("must be a fixed name"), "{message}");
    Ok(())
}

#[test]
fn unknown_controls_names_and_arguments_are_refused() -> Result<(), Box<dyn std::error::Error>> {
    for (name, props, expected) in [
        ("checkbox", "", "no control `checkbox`"),
        ("label", "", "`text` is not set"),
        (
            "label",
            r#""text": "\"Hi\"", "size": "\"tiny\"""#,
            "\"tiny\"",
        ),
        ("label", r#""text": "\"Hi\"", "bold": "true""#, "`bold`"),
        ("label", r#""text": "true""#, "bool, not text"),
    ] {
        let message = refusal(&control(name, props)?);
        assert!(message.contains(expected), "{name} {props}: {message}");
    }
    Ok(())
}

#[test]
fn repeated_hover_nodes_never_share_an_id() -> Result<(), Box<dyn std::error::Error>> {
    let hovering =
        r#"(id: "in", name: "in", kind: Div, hover: [Bg(Theme("element_hover"))]REPEAT)"#;
    let inner = hovering.replace(
        "REPEAT",
        r#", repeat: Some((over: "props.rows", item: "b", index: Some("j")))"#,
    );
    let nested = view(&format!(
        r#"(id: "out", name: "out", kind: Div, repeat: Some((over: "props.rows", item: "a")), children: [{inner}])"#
    ))?;
    let code = generate_zed(&nested, "card.shitae")?;
    assert!(
        code.contains(r#".id(SharedString::from(format!("in-{}-{}", at_0, at_1)))"#),
        "{code}"
    );
    assert!(code.contains("let j = i64::try_from(at_1)"), "{code}");
    let alone = generate_zed(&view(&hovering.replace("REPEAT", ""))?, "card.shitae")?;
    assert!(alone.contains(r#".id("in")"#), "{alone}");
    Ok(())
}

#[test]
fn hover_on_the_root_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = view("")?;
    document.root.hover = vec![shitae_doc::StyleOp::FlexNone];
    assert!(refusal(&document).contains("`hover` on the root"));
    Ok(())
}

#[test]
fn data_driven_styles_print_for_both_targets() -> Result<(), Box<dyn std::error::Error>> {
    let document = view(
        r#"(id: "bar", name: "bar", kind: Div, style: [W(Share("r.share")), Bg(Palette("r.share"))],
            repeat: Some((over: "props.rows", item: "r")))"#,
    )?;
    let plain = generate(&document, "card.shitae")?;
    assert!(
        plain.contains(".w(relative(r.share as f32 / 10000.0))"),
        "{plain}"
    );
    assert!(plain.contains(".bg(palette(r.share))"), "{plain}");
    assert!(
        plain.contains("use shitae_kit_gpui::{Colors, palette};"),
        "{plain}"
    );
    assert!(generate_zed(&document, "card.shitae")?.contains(".bg(palette(r.share, cx))"));
    Ok(())
}

#[test]
fn a_style_must_read_an_int() -> Result<(), Box<dyn std::error::Error>> {
    let document = view(r#"(id: "bar", name: "bar", kind: Div, style: [W(Share("props.size"))])"#)?;
    let refused = generate(&document, "card.shitae");
    assert!(
        matches!(&refused, Err(GenError::Invalid(message)) if message.contains("needs int, found text")),
        "{refused:?}"
    );
    Ok(())
}

#[test]
fn a_conditional_repeat_filters_before_it_draws() -> Result<(), Box<dyn std::error::Error>> {
    let node = |extra: &str, index: &str| {
        view(&format!(
            r#"(id: "r", name: "r", kind: Div, when: Some("r.share > 0"){extra},
                repeat: Some((over: "props.rows", item: "r", index: {index})))"#
        ))
    };
    let plain = generate_zed(&node("", "None")?, "card.shitae")?;
    assert!(plain.contains(".filter(|r| r.share > 0)"), "{plain}");
    let hover = generate_zed(&node(", hover: [FlexNone]", "None")?, "card.shitae")?;
    assert!(hover.contains(".enumerate()"), "{hover}");
    assert!(hover.contains(".filter(|(_, r)| r.share > 0)"), "{hover}");
    let indexed = generate_zed(&node("", "Some(\"i\")")?, "card.shitae")?;
    assert!(indexed.contains(".filter_map("), "{indexed}");
    Ok(())
}
