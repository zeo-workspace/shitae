//! The interpreter over the M1 example: every fixture draws cleanly, and a bad fixture value
//! is reported instead of crashing the canvas.

use std::path::PathBuf;

use shitae_doc::{Document, FixtureSet, Value};
use shitae_render::{ShitaeTheme, render_document};

fn read(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn load() -> (Document, FixtureSet) {
    let document =
        Document::from_ron(&read("question_card.shitae")).unwrap_or_else(|error| panic!("{error}"));
    let fixtures = FixtureSet::from_ron(&read("question_card.fixtures.ron"))
        .unwrap_or_else(|error| panic!("{error}"));
    (document, fixtures)
}

#[test]
fn every_fixture_draws_without_problems() {
    let (document, set) = load();
    let theme = ShitaeTheme::dark();
    for fixture in &set.fixtures {
        let view = render_document(&document, fixture.bound_props(&document.props), &theme);
        assert!(
            view.problems.is_empty(),
            "{}: {:#?}",
            fixture.name,
            view.problems
        );
    }
}

#[test]
fn the_example_uses_only_known_theme_tokens() {
    let (document, _) = load();
    assert_eq!(
        ShitaeTheme::dark().unknown_tokens(&document),
        Vec::<String>::new()
    );
}

#[test]
fn an_out_of_range_selection_is_a_reported_problem() {
    let (document, set) = load();
    let answered = set
        .fixtures
        .iter()
        .find(|fixture| fixture.name == "answered")
        .unwrap_or_else(|| panic!("no `answered` fixture"));
    let mut props = answered.bound_props(&document.props);
    if let Value::Record(fields) = &mut props {
        fields.insert("selected".into(), Value::Int(9));
    }
    let view = render_document(&document, props, &ShitaeTheme::dark());
    assert_eq!(view.problems.len(), 1, "{:#?}", view.problems);
    assert!(
        view.problems[0].contains("qc-answer-label"),
        "{:#?}",
        view.problems
    );
    assert!(
        view.problems[0].contains("out of range"),
        "{:#?}",
        view.problems
    );
}
