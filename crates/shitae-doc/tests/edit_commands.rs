//! Edit commands, history and saving against the M1 example.

use std::path::PathBuf;

use shitae_doc::edit::{fresh_id, parent_of, write_atomically};
use shitae_doc::style::{Space, StyleOp};
use shitae_doc::{
    Content, Document, EditCommand, EditError, EditHistory, Kind, Node, apply_command,
};

fn question_card() -> Document {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/question_card.shitae");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
    Document::from_ron(&text).unwrap_or_else(|error| panic!("{error}"))
}

fn node<'a>(document: &'a Document, id: &str) -> &'a Node {
    document
        .nodes()
        .into_iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

fn apply(document: &Document, command: EditCommand) -> Document {
    apply_command(document, &command).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn set_style_replaces_the_op_of_the_same_kind() {
    let document = question_card();
    let gaps = |d: &Document| {
        node(d, "qc-options")
            .style
            .iter()
            .filter(|op| matches!(op, StyleOp::Gap(_)))
            .count()
    };
    let edited = apply(
        &document,
        EditCommand::SetStyle {
            node: "qc-options".into(),
            op: StyleOp::Gap(Space::S1p5),
        },
    );
    assert_eq!(gaps(&edited), 1);
    assert!(
        node(&edited, "qc-options")
            .style
            .contains(&StyleOp::Gap(Space::S1p5))
    );
    let cleared = apply(
        &edited,
        EditCommand::ClearStyle {
            node: "qc-options".into(),
            like: StyleOp::Gap(Space::S0),
        },
    );
    assert_eq!(gaps(&cleared), 0);
    assert_eq!(
        document,
        question_card(),
        "a command must not change its input"
    );
}

#[test]
fn undo_and_redo_walk_the_snapshots() {
    let original = question_card();
    let mut history = EditHistory::default();
    let renamed = apply(
        &original,
        EditCommand::Rename {
            node: "qc-title".into(),
            name: "heading".into(),
        },
    );
    history.record(original.clone());
    let undone = history
        .undo(renamed.clone())
        .unwrap_or_else(|| panic!("nothing to undo"));
    assert_eq!(undone, original);
    let redone = history
        .redo(undone)
        .unwrap_or_else(|| panic!("nothing to redo"));
    assert_eq!(redone, renamed);
    assert!(!history.can_redo());
}

#[test]
fn moves_and_deletes_keep_the_tree_whole() {
    let document = question_card();
    let moved = apply(
        &document,
        EditCommand::Move {
            node: "qc-footer".into(),
            parent: "qc-root".into(),
            index: 0,
        },
    );
    assert_eq!(moved.root.children[0].id, "qc-footer");
    assert_eq!(moved.nodes().len(), document.nodes().len());
    assert_eq!(parent_of(&moved, "qc-skip"), Some(("qc-footer".into(), 0)));
    let deleted = apply(
        &moved,
        EditCommand::Delete {
            node: "qc-footer".into(),
        },
    );
    assert_eq!(deleted.nodes().len(), document.nodes().len() - 5);
}

#[test]
fn invalid_edits_are_refused() {
    let document = question_card();
    let refuse = |command: EditCommand| apply_command(&document, &command).err();
    assert_eq!(
        refuse(EditCommand::Delete {
            node: "qc-root".into()
        }),
        Some(EditError::Root)
    );
    assert_eq!(
        refuse(EditCommand::Move {
            node: "qc-options".into(),
            parent: "qc-option".into(),
            index: 0
        }),
        Some(EditError::IntoOwnSubtree)
    );
    // `qc-option-label` reads the loop variable `o`; outside the repeat it would not exist.
    let out_of_scope = refuse(EditCommand::Move {
        node: "qc-option-label".into(),
        parent: "qc-root".into(),
        index: 0,
    });
    assert!(
        matches!(out_of_scope, Some(EditError::WouldBreak(ref m)) if m.contains("unknown name `o`")),
        "{out_of_scope:?}"
    );
    let text = Node {
        id: "qc-title".into(),
        name: "dup".into(),
        kind: Kind::Text(Content::Literal("x".into())),
        style: vec![],
        variants: vec![],
        hover: vec![],
        when: None,
        repeat: None,
        children: vec![],
    };
    assert_eq!(
        refuse(EditCommand::Insert {
            parent: "qc-root".into(),
            index: 0,
            node: text
        }),
        Some(EditError::DuplicateId("qc-title".into()))
    );
    assert_eq!(fresh_id(&document, "qc-skip"), "qc-skip-1");
}

#[test]
fn a_save_round_trips_byte_for_byte() {
    let document = apply(
        &question_card(),
        EditCommand::SetStyle {
            node: "qc-root".into(),
            op: StyleOp::P(Space::S4),
        },
    );
    let directory = std::env::temp_dir().join(format!("shitae-save-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap_or_else(|error| panic!("{error}"));
    let path = directory.join("card.shitae");
    let text = document.to_ron().unwrap_or_else(|error| panic!("{error}"));
    write_atomically(&path, &text).unwrap_or_else(|error| panic!("{error}"));
    let saved = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(saved, text);
    let reloaded = Document::from_ron(&saved).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(reloaded, document);
    assert_eq!(
        reloaded.to_ron().unwrap_or_else(|error| panic!("{error}")),
        saved
    );
    let leftovers: Vec<_> = std::fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("{error}"))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(
        leftovers.len(),
        1,
        "temporary file left behind: {leftovers:?}"
    );
    std::fs::remove_dir_all(&directory).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn when_and_variants_are_edited_and_checked() {
    let document = question_card();
    let shown = apply(
        &document,
        EditCommand::SetWhen {
            node: "qc-title".to_owned(),
            when: Some("!props.answered".to_owned()),
        },
    );
    assert_eq!(
        node(&shown, "qc-title").when.as_deref(),
        Some("!props.answered")
    );
    // A condition that is not a bool is refused, so the document stays valid.
    let refused = apply_command(
        &document,
        &EditCommand::SetWhen {
            node: "qc-title".to_owned(),
            when: Some("props.title".to_owned()),
        },
    );
    assert!(matches!(refused, Err(EditError::WouldBreak(_))));

    let variants = node(&document, "qc-option").variants.len();
    let removed = apply(
        &document,
        EditCommand::RemoveVariant {
            node: "qc-option".to_owned(),
            index: 0,
        },
    );
    assert_eq!(node(&removed, "qc-option").variants.len(), variants - 1);
    let rewired = apply(
        &document,
        EditCommand::SetVariantWhen {
            node: "qc-option".to_owned(),
            index: 0,
            when: "i == props.focused".to_owned(),
        },
    );
    assert_eq!(
        node(&rewired, "qc-option").variants[0].when,
        "i == props.focused"
    );
    assert!(matches!(
        apply_command(
            &document,
            &EditCommand::RemoveVariant {
                node: "qc-option".to_owned(),
                index: 99,
            },
        ),
        Err(EditError::NoSuchVariant(..))
    ));
}

#[test]
fn a_drop_into_a_text_node_is_refused() {
    let document = question_card();
    let refused = apply_command(
        &document,
        &EditCommand::Move {
            node: "qc-skip".to_owned(),
            parent: "qc-title".to_owned(),
            index: 0,
        },
    );
    assert!(matches!(refused, Err(EditError::WouldBreak(_))));
}

#[test]
fn only_type_checked_bindings_are_offered() {
    use shitae_doc::{BindingRole, binding_candidates, unused_props};
    let document = question_card();
    let text = binding_candidates(&document, "qc-title", BindingRole::Text);
    assert!(text.contains(&"props.title".to_owned()));
    assert!(text.contains(&"props.options[props.selected].label".to_owned()));
    assert!(
        !text.iter().any(|source| source.starts_with("o.")),
        "o is out of scope here"
    );
    // Inside the repeat, its item and index are offered too.
    let inside = binding_candidates(&document, "qc-option-label", BindingRole::Text);
    assert!(inside.contains(&"o.label".to_owned()) && inside.contains(&"i".to_owned()));
    let conditions = binding_candidates(&document, "qc-option", BindingRole::Condition);
    for expected in [
        "props.answered",
        "!props.answered",
        "o.recommended",
        "i == props.selected",
    ] {
        assert!(
            conditions.contains(&expected.to_owned()),
            "missing {expected}"
        );
    }
    assert_eq!(
        binding_candidates(&document, "qc-options", BindingRole::List),
        vec!["props.options".to_owned()]
    );
    assert_eq!(
        unused_props(&document),
        vec!["on_skip".to_owned(), "on_answer".to_owned()]
    );
}

#[test]
fn a_variant_gets_its_own_style() {
    use shitae_doc::Variant;
    use shitae_doc::style::{Radius, TextSize};
    let document = question_card();
    let added = apply(
        &document,
        EditCommand::AddVariant {
            node: "qc-title".to_owned(),
            variant: Variant {
                when: "props.answered".to_owned(),
                style: Vec::new(),
            },
        },
    );
    let index = node(&added, "qc-title").variants.len() - 1;
    let styled = apply(
        &added,
        EditCommand::SetVariantStyle {
            node: "qc-title".to_owned(),
            index,
            op: StyleOp::TextSize(TextSize::Sm),
        },
    );
    let restyled = apply(
        &styled,
        EditCommand::SetVariantStyle {
            node: "qc-title".to_owned(),
            index,
            op: StyleOp::TextSize(TextSize::Xs),
        },
    );
    // One op per kind, in the variant only; the base style is untouched.
    assert_eq!(
        node(&restyled, "qc-title").variants[index].style,
        vec![StyleOp::TextSize(TextSize::Xs)]
    );
    assert_eq!(
        node(&restyled, "qc-title").style,
        node(&document, "qc-title").style
    );
    let cleared = apply(
        &restyled,
        EditCommand::ClearVariantStyle {
            node: "qc-title".to_owned(),
            index,
            like: StyleOp::TextSize(TextSize::Base),
        },
    );
    assert!(node(&cleared, "qc-title").variants[index].style.is_empty());
    assert!(matches!(
        apply_command(
            &document,
            &EditCommand::SetVariantStyle {
                node: "qc-title".to_owned(),
                index: 99,
                op: StyleOp::Rounded(Radius::Md),
            },
        ),
        Err(EditError::NoSuchVariant(..))
    ));
}

#[test]
fn props_are_added_and_removed_only_when_safe() {
    use shitae_doc::{PropDecl, PropType};
    let document = question_card();
    let prop = PropDecl {
        name: "subtitle".to_owned(),
        ty: PropType::Text,
    };
    let added = apply(&document, EditCommand::AddProp { prop: prop.clone() });
    assert!(added.props.contains(&prop));
    assert!(matches!(
        apply_command(&added, &EditCommand::AddProp { prop }),
        Err(EditError::DuplicateProp(_))
    ));
    let removed = apply(
        &added,
        EditCommand::RemoveProp {
            name: "subtitle".to_owned(),
        },
    );
    assert_eq!(removed.props, document.props);
    let renamed = apply(
        &added,
        EditCommand::RenameProp {
            from: "subtitle".to_owned(),
            to: "caption".to_owned(),
        },
    );
    assert!(renamed.props.iter().any(|prop| prop.name == "caption"));
    // Not a Rust identifier: the generated struct could not hold it.
    assert!(matches!(
        apply_command(
            &added,
            &EditCommand::RenameProp {
                from: "subtitle".to_owned(),
                to: "Sub title".to_owned(),
            },
        ),
        Err(EditError::WouldBreak(_))
    ));
    // Read by the title node: renaming it would break the binding.
    assert!(matches!(
        apply_command(
            &document,
            &EditCommand::RenameProp {
                from: "title".to_owned(),
                to: "heading".to_owned(),
            },
        ),
        Err(EditError::WouldBreak(_))
    ));
    // `title` is read by the title node: removing it would break the document.
    assert!(matches!(
        apply_command(
            &document,
            &EditCommand::RemoveProp {
                name: "title".to_owned(),
            },
        ),
        Err(EditError::WouldBreak(_))
    ));
}
