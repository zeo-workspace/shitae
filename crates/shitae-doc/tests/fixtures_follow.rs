//! Fixtures follow the props edits the designer makes, so an edit never leaves every fixture
//! reporting a prop as missing or unknown.

use std::path::PathBuf;

use shitae_doc::value::{PropDecl, PropType};
use shitae_doc::{Document, EditCommand, FixtureSet, apply_command};

fn example(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"))
}

fn mismatches(document: &Document, fixtures: &FixtureSet) -> Vec<String> {
    fixtures
        .fixtures
        .iter()
        .flat_map(|fixture| fixture.mismatches(&document.props))
        .collect()
}

#[test]
fn fixtures_follow_add_rename_and_remove() {
    let mut document = Document::from_ron(&example("question_card.shitae"))
        .unwrap_or_else(|error| panic!("{error}"));
    let mut fixtures = FixtureSet::from_ron(&example("question_card.fixtures.ron"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(mismatches(&document, &fixtures), Vec::<String>::new());

    let commands = [
        EditCommand::AddProp {
            prop: PropDecl {
                name: "subtitle".to_owned(),
                ty: PropType::Text,
            },
        },
        EditCommand::RenameProp {
            from: "subtitle".to_owned(),
            to: "caption".to_owned(),
        },
        EditCommand::RemoveProp {
            name: "caption".to_owned(),
        },
    ];
    let mut seen = Vec::new();
    for command in &commands {
        document = apply_command(&document, command).unwrap_or_else(|error| panic!("{error}"));
        fixtures.follow_prop_edit(command);
        assert_eq!(mismatches(&document, &fixtures), Vec::<String>::new());
        seen.push(fixtures.clone());
    }
    let printed = seen[1].to_ron().unwrap_or_else(|error| panic!("{error}"));
    assert!(printed.contains("\"caption\""), "{printed}");
    let reread = FixtureSet::from_ron(&printed).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(reread, seen[1]);
    assert_eq!(
        seen[2],
        FixtureSet::from_ron(&example("question_card.fixtures.ron"))
            .unwrap_or_else(|error| panic!("{error}"))
    );
}
