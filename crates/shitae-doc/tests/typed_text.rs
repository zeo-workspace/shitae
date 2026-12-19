//! What typing in a bound text field, and its `bind` switch, turn into.

use std::path::PathBuf;

use shitae_doc::typed_text::{switched, typed_content};
use shitae_doc::{Content, Document, EditCommand, Kind, apply_command};

fn question_card() -> Document {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/question_card.shitae");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
    Document::from_ron(&text).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn words_become_text_and_expressions_stay_bound() {
    let document = question_card();
    for words in [
        "Skip",
        "Skip this one.",
        "Don't ask",
        "Read the props. Then go",
        "Está bem",
        "",
        "props",
    ] {
        assert_eq!(
            typed_content(&document, "qc-skip-label", words),
            Content::Literal(words.to_owned()),
            "{words:?}"
        );
    }
    for expression in [
        "props.title",
        "\"Skip\"",
        "42",
        // Wrong, but clearly meant as bindings: kept, so the edit is refused with a reason.
        "props.titel",
        "props.options[",
        "props.answered",
    ] {
        assert_eq!(
            typed_content(&document, "qc-skip-label", expression),
            Content::Bind(expression.to_owned()),
            "{expression:?}"
        );
    }
}

#[test]
fn the_switch_is_always_accepted_and_keeps_the_words() {
    let document = question_card();
    let set = |content: Content| EditCommand::SetKind {
        node: "qc-skip-label".into(),
        kind: Kind::Text(content),
    };
    let words = Content::Literal("Skip".into());
    let bound = switched(&words).unwrap_or_else(|| panic!("no switch"));
    assert_eq!(bound, Content::Bind("\"Skip\"".into()));
    assert!(apply_command(&document, &set(bound.clone())).is_ok());
    assert_eq!(switched(&bound), Some(words));
    assert_eq!(switched(&Content::Literal("say \"hi\"".into())), None);
}
