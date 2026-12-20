//! The small styles in the generated code (`examples/thread_list.shitae`), for both targets.

use std::path::PathBuf;

use shitae_doc::{Document, Kind, StyleOp, check_document};
use shitae_gen::{GenError, generate, generate_fixture_adapter, generate_zed};

const SOURCE: &str = "examples/thread_list.shitae";
type Outcome = Result<(), Box<dyn std::error::Error>>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn thread_list() -> Result<Document, Box<dyn std::error::Error>> {
    Ok(Document::from_ron(&std::fs::read_to_string(
        root().join(SOURCE),
    )?)?)
}

#[test]
fn the_checked_in_harness_code_is_what_the_document_generates() -> Outcome {
    let document = thread_list()?;
    let generated = root().join("crates/shitae-equiv/src/generated");
    assert_eq!(
        std::fs::read_to_string(generated.join("thread_list.rs"))?,
        generate(&document, SOURCE)?
    );
    assert_eq!(
        std::fs::read_to_string(generated.join("thread_list_fixtures.rs"))?,
        generate_fixture_adapter(&document, SOURCE, "super::thread_list")?
    );
    Ok(())
}

#[test]
fn the_monospaced_font_is_the_targets_own() -> Outcome {
    let document = thread_list()?;
    let plain = generate(&document, SOURCE)?;
    assert!(plain.contains(".font_family(MONO_FONT)"));
    assert!(plain.contains("use shitae_kit_gpui::{Colors, MONO_FONT};"));
    let zed = generate_zed(&document, SOURCE)?;
    assert!(zed.contains(".font_buffer(cx)") && !zed.contains("MONO_FONT"));
    Ok(())
}

#[test]
fn a_root_is_not_placed_and_opacity_has_an_end() -> Outcome {
    let mut document = thread_list()?;
    document.root.style.push(StyleOp::Absolute);
    assert!(matches!(
        generate(&document, SOURCE),
        Err(GenError::Unsupported { .. })
    ));
    let mut document = thread_list()?;
    document.root.style.push(StyleOp::Opacity(101));
    assert!(
        check_document(&document)
            .iter()
            .any(|found| found.message.contains("opacity"))
    );
    Ok(())
}

/// The canvas draws every control in a box; a label that gives way needs that box in the
/// product too, or the two would shrink differently.
#[test]
fn a_cut_label_keeps_its_box_and_takes_fixed_options_only() -> Outcome {
    let label = |truncate: &str| -> Result<String, Box<dyn std::error::Error>> {
        let mut document = thread_list()?;
        let node = &mut document.root.children[2];
        node.style.clear();
        node.kind = Kind::Component {
            name: "label".into(),
            props: [
                ("text", "props.note"),
                ("mono", "true"),
                ("truncate", truncate),
            ]
            .map(|(name, source)| (name.to_owned(), source.to_owned()))
            .into(),
        };
        Ok(generate_zed(&document, SOURCE)?)
    };
    let view = label("true")?;
    let call = view
        .split("Label::new(props.note.clone())")
        .nth(1)
        .unwrap_or_default();
    assert!(call.trim_start().starts_with(".buffer_font(cx)"), "{view}");
    assert!(call.contains(".truncate()"));
    assert!(
        view.contains("div().child(\n") || view.contains("div()\n"),
        "{view}"
    );
    let refused = label("props.note == props.note");
    assert!(refused.is_err());
    Ok(())
}
