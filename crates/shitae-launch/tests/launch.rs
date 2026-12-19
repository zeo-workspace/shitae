//! The launcher: what it reads from a project's sources, what it writes, and the refusal
//! when the project's workspace does not list it (dx would then never patch the project).

use std::path::{Path, PathBuf};

use shitae_launch::launch::{LaunchError, prepare};
use shitae_launch::scan::{ArgumentType, ScanError, module_path_of, scan_crate};
use shitae_launch::write::{launcher_main, package_name};

/// A fresh directory under the system temp dir, removed when dropped.
struct TempProject(PathBuf);

impl TempProject {
    fn new(tag: &str) -> TempProject {
        let dir = std::env::temp_dir().join(format!("shitae-launch-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
        TempProject(dir)
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.0.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap_or_else(|error| panic!("{error}"));
        }
        std::fs::write(&path, text).unwrap_or_else(|error| panic!("{error}"));
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ROW: &str = r#"
use gpui::SharedString;
/// Not a component: no marker.
pub fn helper() {}
#[shitae_component::component]
pub fn option_row(label: SharedString, recommended: bool, count: i64, note: String) -> impl IntoElement {}
pub mod nested {
    #[shitae_component::component]
    pub fn badge(text: gpui::SharedString) -> impl IntoElement {}
}
"#;

#[test]
fn components_are_found_with_their_paths_and_arguments() {
    let project = TempProject::new("scan");
    project.write("src/lib.rs", "pub mod rows;");
    project.write("src/rows/mod.rs", ROW);
    let found = scan_crate(&project.0.join("src")).unwrap_or_else(|error| panic!("{error}"));
    let summary: Vec<(String, Vec<String>, Vec<ArgumentType>)> = found
        .iter()
        .map(|c| {
            (
                c.name.clone(),
                c.module_path.clone(),
                c.arguments.iter().map(|(_, ty)| *ty).collect(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                "badge".to_owned(),
                vec!["rows".to_owned(), "nested".to_owned()],
                vec![ArgumentType::SharedString]
            ),
            (
                "option_row".to_owned(),
                vec!["rows".to_owned()],
                vec![
                    ArgumentType::SharedString,
                    ArgumentType::Bool,
                    ArgumentType::Int,
                    ArgumentType::String
                ]
            ),
        ]
    );
}

#[test]
fn module_paths_follow_cargo_layout() {
    let src = Path::new("/p/src");
    assert!(module_path_of(src, Path::new("/p/src/lib.rs")).is_empty());
    assert_eq!(module_path_of(src, Path::new("/p/src/a/b.rs")), ["a", "b"]);
    assert_eq!(module_path_of(src, Path::new("/p/src/a/mod.rs")), ["a"]);
}

#[test]
fn an_argument_a_document_cannot_fill_is_refused() {
    let project = TempProject::new("unsupported");
    project.write(
        "src/lib.rs",
        "#[shitae_component::component]\npub fn row(width: f32) -> impl IntoElement {}",
    );
    let error = scan_crate(&project.0.join("src")).err();
    assert!(
        matches!(&error, Some(ScanError::Unsupported { problem, .. }) if problem.contains("argument `width`")),
        "{error:?}"
    );
}

#[test]
fn two_components_with_one_name_are_refused() {
    let project = TempProject::new("duplicate");
    let marked = "#[shitae_component::component]\npub fn row() -> impl IntoElement {}";
    project.write("src/lib.rs", "pub mod a; pub mod b;");
    project.write("src/a.rs", marked);
    project.write("src/b.rs", marked);
    assert!(matches!(
        scan_crate(&project.0.join("src")),
        Err(ScanError::Duplicate(name, _, _)) if name == "row"
    ));
}

#[test]
fn the_generated_main_is_rust_and_calls_each_component() {
    let project = TempProject::new("generate");
    project.write("src/lib.rs", ROW);
    let found = scan_crate(&project.0.join("src")).unwrap_or_else(|error| panic!("{error}"));
    let source = launcher_main(
        "my-components",
        &found,
        Path::new("/views/card \"quoted\".shitae"),
        None,
    );
    syn::parse_file(&source).unwrap_or_else(|error| panic!("{error}\n{source}"));
    assert!(
        source.contains("my_components::nested::badge(text)"),
        "{source}"
    );
    assert!(
        source.contains(
            r#"components.register("badge", draw_badge, &[("text", shitae::PropType::Text)]);"#
        ),
        "{source}"
    );
    assert!(
        source.contains(r#""/views/card \"quoted\".shitae""#),
        "{source}"
    );
}

#[test]
fn the_package_name_is_read_from_the_package_table() {
    let manifest =
        "[workspace]\nname = \"not this\"\n[package]\nname = \"rows\"\nversion = \"0.1.0\"\n";
    assert_eq!(package_name(manifest).as_deref(), Some("rows"));
}

#[test]
fn a_workspace_that_does_not_list_the_launcher_is_refused() {
    let project = TempProject::new("member");
    project.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"rows\"]\n",
    );
    project.write(
        "rows/Cargo.toml",
        "[package]\nname = \"rows\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    project.write("rows/src/lib.rs", ROW);
    let result = prepare(
        &project.0.join("rows"),
        Path::new("/nowhere/shitae"),
        Path::new("/nowhere/view.shitae"),
        None,
    );
    assert!(
        matches!(&result, Err(LaunchError::NotAMember { .. })),
        "{:?}",
        result.err()
    );
}
