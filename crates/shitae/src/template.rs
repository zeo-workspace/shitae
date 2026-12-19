//! What a new design starts from: an empty screen, or one of the examples.

use std::path::{Path, PathBuf};

use shitae_doc::edit::write_atomically;

use crate::fixtures_beside;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Empty,
    QuestionCard,
    MessageList,
}

const QUESTION_CARD: (&str, &str) = (
    include_str!("../../../examples/question_card.shitae"),
    include_str!("../../../examples/question_card.fixtures.ron"),
);
const MESSAGE_LIST: (&str, &str) = (
    include_str!("../../../examples/message_list.shitae"),
    include_str!("../../../examples/message_list.fixtures.ron"),
);

/// The view's name is a Rust function's: lower case, digits and `_`, not starting with a digit.
fn view_name(stem: &str) -> String {
    let name: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    match name.chars().next() {
        Some(first) if first.is_ascii_alphabetic() => name,
        _ => format!("view_{name}"),
    }
}

impl Template {
    pub fn file_name(self) -> &'static str {
        match self {
            Template::Empty => "new_design.shitae",
            Template::QuestionCard => "question_card.shitae",
            Template::MessageList => "message_list.shitae",
        }
    }

    fn texts(self, stem: &str) -> (String, String) {
        let (document, fixtures) = match self {
            Template::Empty => {
                let document = format!(
                    "(\n    shitae: 1,\n    name: \"{}\",\n    props: [],\n    root: (\n        id: \"root\",\n        name: \"Screen\",\n        kind: Column,\n        style: [W(Px(400.0)), P(S3), Gap(S2), Rounded(Lg), Bg(Theme(\"surface\")), TextColor(Theme(\"text\"))],\n        children: [(id: \"title\", name: \"title\", kind: Text(Literal(\"New design\")))],\n    ),\n)\n",
                    view_name(stem)
                );
                return (document, shitae_doc::FixtureSet::STARTER.to_owned());
            }
            Template::QuestionCard => QUESTION_CARD,
            Template::MessageList => MESSAGE_LIST,
        };
        (document.to_owned(), fixtures.to_owned())
    }

    /// Writes the design and its examples. Never over a file that exists.
    pub fn write(self, chosen: &Path) -> Result<PathBuf, String> {
        let mut document = chosen.to_owned();
        if document
            .extension()
            .is_none_or(|extension| extension != "shitae")
        {
            let mut name = document.file_name().unwrap_or_default().to_owned();
            name.push(".shitae");
            document.set_file_name(name);
        }
        let fixtures = fixtures_beside(&document)?;
        for path in [&document, &fixtures] {
            if path.exists() {
                return Err(format!(
                    "{} already exists. Choose another name, or open it.",
                    path.display()
                ));
            }
        }
        let stem = document.file_stem().unwrap_or_default().to_string_lossy();
        let (design, examples) = self.texts(&stem);
        for (path, text) in [(&fixtures, examples), (&document, design)] {
            write_atomically(path, &text)
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
        Ok(document)
    }
}

#[cfg(test)]
mod tests {
    use shitae_doc::{Document, FixtureSet, check_document};

    use super::{Template, view_name};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn every_template_is_a_valid_design() -> TestResult {
        for template in [
            Template::Empty,
            Template::QuestionCard,
            Template::MessageList,
        ] {
            let (document, fixtures) = template.texts("My screen");
            assert!(check_document(&Document::from_ron(&document)?).is_empty());
            assert!(!FixtureSet::from_ron(&fixtures)?.fixtures.is_empty());
        }
        Ok(())
    }

    #[test]
    fn a_file_name_becomes_a_rust_name() {
        assert_eq!(view_name("My screen"), "my_screen");
        assert_eq!(view_name("2nd"), "view_2nd");
    }

    #[test]
    fn writes_beside_and_never_over() -> TestResult {
        let root = std::env::temp_dir().join(format!("shitae-template-{}", std::process::id()));
        std::fs::create_dir_all(&root)?;
        let written = Template::Empty.write(&root.join("a"))?;
        assert_eq!(written, root.join("a.shitae"));
        assert!(root.join("a.fixtures.ron").is_file());
        assert!(Template::Empty.write(&written).is_err());
        std::fs::remove_dir_all(&root)?;
        Ok(())
    }
}
