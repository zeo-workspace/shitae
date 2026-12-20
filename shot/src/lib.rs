//! Pictures of a design, with no window and no display: for an agent to see what it drew, and
//! for a check to notice what changed. `run_with` is the whole program, so a project with a
//! design system of its own (Zed's, in `kit-zed`) gets the same one.

mod args;
mod draw;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, AssetSource, HeadlessAppContext};
use image::RgbaImage;
use shitae::{ComponentRegistry, ShitaeTheme, fixtures_beside, json_line, log_event};
use shitae_doc::{Document, Fixture, FixtureSet, check_document};
use shitae_render::DesignHooks;

use crate::args::{Args, HELP};
use crate::draw::Picture;

/// The program: `args` without the program's name. `assets` and `set_up` as in
/// `shitae::run_with`.
pub fn run_with(
    args: impl Iterator<Item = OsString>,
    assets: impl AssetSource,
    components: ComponentRegistry,
    set_up: impl FnOnce(&mut App) -> Result<ShitaeTheme, String>,
) -> ExitCode {
    let args = match args::parse(args) {
        Ok(Some(args)) => args,
        Ok(None) => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("shitae-shot: {error}\n\n{HELP}");
            return ExitCode::from(2);
        }
    };
    match shoot(&args, assets, components, set_up) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            log_event("shot_failed", &[("error", error)]);
            ExitCode::from(2)
        }
    }
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// An example's name as part of a file name.
fn slug(name: &str) -> String {
    let dashed: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    dashed
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase()
}

/// The examples to draw, each with its file's name. Two that would share a file are refused:
/// one picture would silently replace the other.
fn chosen<'a>(
    args: &Args,
    document: &Document,
    fixtures: &'a FixtureSet,
) -> Result<Vec<(&'a Fixture, String)>, String> {
    let known = |name: &String| {
        fixtures
            .fixtures
            .iter()
            .any(|fixture| fixture.name == *name)
    };
    if let Some(unknown) = args.examples.iter().find(|name| !known(name)) {
        let names: Vec<_> = fixtures.fixtures.iter().map(|f| f.name.as_str()).collect();
        return Err(format!(
            "no example {unknown:?}; there are: {}",
            names.join(", ")
        ));
    }
    let mut out: Vec<(&Fixture, String)> = Vec::new();
    for fixture in &fixtures.fixtures {
        if !args.examples.is_empty() && !args.examples.contains(&fixture.name) {
            continue;
        }
        let file = format!("{}.{}.png", document.name, slug(&fixture.name));
        if let Some((other, _)) = out.iter().find(|(_, taken)| *taken == file) {
            return Err(format!(
                "examples {:?} and {:?} would both be {file}; rename one",
                other.name, fixture.name
            ));
        }
        out.push((fixture, file));
    }
    Ok(out)
}

/// How a new picture relates to the kept one.
enum Change {
    Same,
    New,
    Resized,
    Pixels(usize),
}

fn change(kept: &Path, new: &RgbaImage) -> Result<Change, String> {
    if !kept.is_file() {
        return Ok(Change::New);
    }
    let old = image::open(kept)
        .map_err(|error| format!("{}: {error}", kept.display()))?
        .into_rgba8();
    if old.dimensions() != new.dimensions() {
        return Ok(Change::Resized);
    }
    let differing = old
        .pixels()
        .zip(new.pixels())
        .filter(|(a, b)| a != b)
        .count();
    Ok(match differing {
        0 => Change::Same,
        count => Change::Pixels(count),
    })
}

fn save(picture: &Picture, file: &Path) -> Result<(), String> {
    picture
        .image
        .save(file)
        .map_err(|error| format!("{}: {error}", file.display()))
}

/// Draws, writes and compares. `false` when a picture changed or did not draw as designed.
fn shoot(
    args: &Args,
    assets: impl AssetSource,
    components: ComponentRegistry,
    set_up: impl FnOnce(&mut App) -> Result<ShitaeTheme, String>,
) -> Result<bool, String> {
    let at = |error: String| format!("{}: {error}", args.document.display());
    let document = Document::from_ron(&read(&args.document)?).map_err(|e| at(e.to_string()))?;
    let fixtures_path: PathBuf = match &args.fixtures {
        Some(path) => path.clone(),
        None => fixtures_beside(&args.document)?,
    };
    let fixtures = match &args.fixtures {
        // As in the editor: a design without an examples file has one empty example.
        None if !fixtures_path.exists() => FixtureSet::STARTER.to_owned(),
        _ => read(&fixtures_path)?,
    };
    let fixtures = FixtureSet::from_ron(&fixtures)
        .map_err(|error| format!("{}: {error}", fixtures_path.display()))?;
    let chosen = chosen(args, &document, &fixtures)?;
    let warnings: Vec<String> = check_document(&document)
        .iter()
        .map(ToString::to_string)
        .collect();
    for directory in args.out.iter() {
        std::fs::create_dir_all(directory)
            .map_err(|error| format!("{}: {error}", directory.display()))?;
    }

    // The editor's own text system and fallback font, so letters fall on the same pixels.
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(assets), || {
        gpui_platform::current_headless_renderer()
    });
    let theme = cx.update(set_up)?;
    let unknown = theme.unknown_tokens(&document);
    let hooks = DesignHooks {
        components,
        ..DesignHooks::default()
    };
    let document = Rc::new(document);
    let mut as_designed = warnings.is_empty() && unknown.is_empty();
    for problem in warnings.into_iter().chain(
        unknown
            .into_iter()
            .map(|name| format!("unknown color `{name}`")),
    ) {
        log_event("design_problem", &[("problem", problem)]);
    }
    for (fixture, file) in chosen {
        let props = fixture.bound_props(&document.props);
        let picture = draw::draw(
            &mut cx,
            &document,
            &props,
            &theme,
            &hooks,
            (args.width, args.scale),
        )
        .map_err(|error| format!("example {:?}: {error}", fixture.name))?;
        as_designed &= picture.problems.is_empty();
        let change = args
            .compare
            .as_ref()
            .map(|directory| change(&directory.join(&file), &picture.image))
            .transpose()?;
        let (changed, compared) = match change {
            None => (true, "not compared".to_owned()),
            Some(Change::Same) => (false, "same".to_owned()),
            Some(Change::New) => (true, "new".to_owned()),
            Some(Change::Resized) => (true, "another size".to_owned()),
            Some(Change::Pixels(count)) => (true, format!("{count} pixels differ")),
        };
        as_designed &= !(changed && args.compare.is_some());
        let written = args
            .out
            .as_ref()
            .filter(|_| changed)
            .map(|dir| dir.join(&file));
        if let Some(path) = &written {
            save(&picture, path)?;
        }
        println!(
            "{}",
            json_line(&[
                ("example", fixture.name.clone()),
                (
                    "file",
                    written.map_or(file, |path| path.display().to_string())
                ),
                (
                    "size",
                    format!("{}x{}", picture.image.width(), picture.image.height())
                ),
                ("compared", compared),
                ("problems", picture.problems.join("; ")),
            ])
        );
    }
    Ok(as_designed)
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn names_become_file_names() {
        assert_eq!(slug("full count"), "full-count");
        assert_eq!(slug("../Über — 2"), "über-2");
    }
}
