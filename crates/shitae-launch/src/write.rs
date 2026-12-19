//! The launcher crate `shitae-launch` writes into the project's workspace: a manifest and a
//! `main.rs` holding one adapter per component. Both are regenerated on every launch.

use std::fmt::Write as _;
use std::path::Path;

use crate::scan::FoundComponent;

/// The launcher's package name; `dx serve --package` selects it in the project's workspace.
pub const LAUNCHER_PACKAGE: &str = "shitae-launcher";

const HEADER: &str = "# Written by shitae-launch on every launch; edits here are overwritten.";

/// `[package] name` of a crate manifest. A line scan, not a TOML parser: the name is always a
/// plain `name = "…"` line in `[package]`, and this is the only key read.
pub fn package_name(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        if in_package
            && let Some(rest) = line.strip_prefix("name")
            && let Some(value) = rest.trim_start().strip_prefix('=')
        {
            return Some(value.trim().trim_matches('"').to_owned());
        }
    }
    None
}

/// Paths in TOML basic strings: backslashes and quotes escaped.
fn toml_string(path: &Path) -> String {
    let text = path.display().to_string();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn launcher_manifest(project_package: &str, project_dir: &Path, shitae_dir: &Path) -> String {
    format!(
        "{HEADER}\n[package]\nname = \"{LAUNCHER_PACKAGE}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
         publish = false\n\n[dependencies]\n\
         # Shitae itself, with component calls routed through Subsecond (hot patching).\n\
         shitae = {{ path = {}, features = [\"hot-reload\"] }}\n\
         {project_package} = {{ path = {} }}\n",
        toml_string(shitae_dir),
        toml_string(project_dir),
    )
}

/// The launcher's `main.rs`: an adapter per component, registered by name, then the editor.
pub fn launcher_main(
    project_package: &str,
    components: &[FoundComponent],
    document: &Path,
    fixtures: Option<&Path>,
) -> String {
    let crate_ident = project_package.replace('-', "_");
    let mut out = String::from(
        "// Written by shitae-launch on every launch; edits here are overwritten.\n\
         // One adapter per `#[shitae_component::component]`: it takes each argument out of the\n\
         // record the document evaluated, converts it, and calls the component.\n\n\
         use std::process::ExitCode;\n\n\
         use shitae::gpui::IntoElement as _;\n\
         use shitae::{ComponentRegistry, Value, take_argument};\n",
    );
    for component in components {
        let mut path = vec![crate_ident.clone()];
        path.extend(component.module_path.iter().cloned());
        path.push(component.name.clone());
        let names: Vec<&str> = component
            .arguments
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        let _ = write!(
            out,
            "\n#[allow(unused_mut)]\nfn draw_{}(mut arguments: Value) -> Result<shitae::gpui::AnyElement, String> {{\n",
            component.name
        );
        for (name, ty) in &component.arguments {
            let _ = writeln!(
                out,
                "    let {name} = take_argument::<{}>(&mut arguments, {name:?})?;",
                ty.rust()
            );
        }
        let _ = write!(
            out,
            "    Ok({}({}).into_any_element())\n}}\n",
            path.join("::"),
            names.join(", ")
        );
    }
    out.push_str(
        "\nfn main() -> ExitCode {\n    let mut components = ComponentRegistry::default();\n",
    );
    for component in components {
        let signature: Vec<String> = component
            .arguments
            .iter()
            .map(|(name, ty)| format!("({name:?}, {})", ty.document_type()))
            .collect();
        let _ = writeln!(
            out,
            "    components.register({:?}, draw_{}, &[{}]);",
            component.name,
            component.name,
            signature.join(", ")
        );
    }
    let mut paths = vec![format!("{:?}", document.display().to_string())];
    if let Some(fixtures) = fixtures {
        paths.push(format!("{:?}", fixtures.display().to_string()));
    }
    let _ = write!(
        out,
        "    let args = [{}].into_iter().map(std::ffi::OsString::from);\n    shitae::run(args, components)\n}}\n",
        paths.join(", ")
    );
    out
}
