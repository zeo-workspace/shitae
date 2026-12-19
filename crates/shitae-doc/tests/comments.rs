//! Comments survive a save, beside what they described; unknown fields are refused.

use std::path::PathBuf;

use shitae_doc::{Document, EditCommand, FixtureSet, StyleOp, apply_command};

const COMMENTED: &str = r#"// File header.
(
    shitae: 1, // the format
    name: "card",
    props: [
        // What the card asks.
        (name: "title", ty: Text),
        (name: "open", ty: Bool), // false once answered
    ],
    // The whole card.
    root: (
        id: "root", name: "Card", kind: Column,
        style: [
            /* tight on purpose */
            Gap(S1),
            P(S2),
            // nothing after the padding
        ],
        children: [
            // The heading: "quoted // text" is not a comment start.
            (id: "a", name: "a", kind: Text(Literal("// not a comment, /* nor this */"))),
            (
                id: "b", name: "b", kind: Text(Bind("props.title")),
                // Hidden once answered.
                when: Some("props.open"),
            ),
        ],
    ),
)
// The end.
"#;

fn read(text: &str) -> Document {
    Document::from_ron(text).unwrap_or_else(|error| panic!("{error}"))
}

fn save(document: &Document, source: &str) -> String {
    let saved = document
        .to_ron_keeping(source)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(&read(&saved), document, "comments changed the document");
    saved
}

fn apply(document: &Document, command: EditCommand) -> Document {
    apply_command(document, &command).unwrap_or_else(|error| panic!("{error}"))
}

/// The trimmed line after the one holding `comment`.
fn line_after<'a>(text: &'a str, comment: &str) -> &'a str {
    let mut lines = text.lines().skip_while(|line| !line.contains(comment));
    assert!(
        lines.next().is_some(),
        "`{comment}` is missing from:\n{text}"
    );
    lines.next().unwrap_or_default().trim()
}

#[test]
fn every_comment_stays_beside_its_item() {
    let saved = save(&read(COMMENTED), COMMENTED);
    assert!(saved.starts_with("// File header.\n(\n"), "{saved}");
    assert!(saved.ends_with(")\n// The end.\n"), "{saved}");
    assert!(saved.contains("    shitae: 1, // the format\n"), "{saved}");
    assert!(line_after(&saved, "// The whole card.").starts_with("root:"));
    assert_eq!(line_after(&saved, "/* tight on purpose */"), "Gap(S1),");
    assert_eq!(line_after(&saved, "// nothing after the padding"), "],");
    assert!(line_after(&saved, "// Hidden once answered.").starts_with("when:"));
    assert!(saved.contains("false once answered"), "{saved}");
    assert_eq!(saved.matches("What the card asks").count(), 1);
}

#[test]
fn a_comment_after_the_last_item_without_a_comma_stays_last() {
    let source = COMMENTED.replacen("            P(S2),\n", "            P(S2)\n", 1);
    assert_ne!(source, COMMENTED);
    let saved = save(&read(&source), &source);
    assert_eq!(line_after(&saved, "// nothing after the padding"), "],");
}

#[test]
fn saving_again_changes_nothing() {
    let first = save(&read(COMMENTED), COMMENTED);
    assert_eq!(save(&read(&first), &first), first);
}

#[test]
fn a_comment_follows_a_moved_node_and_dies_with_a_deleted_one() {
    let moved = apply(
        &read(COMMENTED),
        EditCommand::Move {
            node: "a".into(),
            parent: "root".into(),
            index: 1,
        },
    );
    let saved = save(&moved, COMMENTED);
    let heading = saved.find("The heading").unwrap_or_default();
    assert!(
        heading > saved.find("id: \"b\"").unwrap_or(usize::MAX),
        "{saved}"
    );

    let deleted = apply(&read(COMMENTED), EditCommand::Delete { node: "a".into() });
    let saved = save(&deleted, COMMENTED);
    assert!(!saved.contains("The heading"), "{saved}");
    assert!(saved.contains("Hidden once answered"), "{saved}");
}

#[test]
fn a_comment_outlives_the_field_it_described() {
    let mut document = read(COMMENTED);
    document.root.children[1].when = None;
    document
        .root
        .style
        .retain(|op| !matches!(op, StyleOp::Gap(_)));
    let saved = save(&document, COMMENTED);
    assert!(saved.contains("Hidden once answered"), "{saved}");
    assert!(line_after(&saved, "tight on purpose").starts_with("style:"));
}

#[test]
fn the_examples_keep_their_comments() {
    let example = |name: &str| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples")
            .join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"))
    };
    let text = example("question_card.shitae");
    assert!(save(&read(&text), &text).starts_with("// The question card of mockup 02"));
    let text = example("question_card.fixtures.ron");
    let fixtures = FixtureSet::from_ron(&text).unwrap_or_else(|error| panic!("{error}"));
    let saved = fixtures
        .to_ron_keeping(&text)
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(saved.starts_with("// The six states of mockup 02."));
    assert_eq!(FixtureSet::from_ron(&saved).ok(), Some(fixtures));
}

#[test]
fn an_unknown_field_is_refused_by_name() {
    for (at, with) in [
        ("shitae: 1,", "shitae: 1, future: 2,"),
        ("id: \"root\",", "id: \"root\", future: 2,"),
        ("(name: \"title\",", "(future: 2, name: \"title\","),
    ] {
        let error = match Document::from_ron(&COMMENTED.replacen(at, with, 1)) {
            Ok(_) => panic!("accepted {with}"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("future"), "{error}");
    }
    assert!(FixtureSet::from_ron("(fixtures: [(name: \"a\", props: {}, future: 2)])").is_err());
}

#[test]
fn a_newer_file_is_refused_for_its_version_not_its_fields() {
    let newer = COMMENTED.replacen("shitae: 1,", "shitae: 2, future: 2,", 1);
    let error = Document::from_ron(&newer)
        .map(|_| ())
        .map_err(|e| e.to_string());
    assert!(
        matches!(&error, Err(text) if text.contains("newer")),
        "{error:?}"
    );
}
