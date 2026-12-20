//! Shitae as a library: the editor window, so a project launcher (`shitae launch`) can run
//! it with the project's Rust components linked in. The `shitae` binary is the same window
//! with no components.
//!
//! Arguments: `[<view.shitae> [<view.fixtures.ron>]]` — the fixtures default to the document's
//! path with `.shitae` replaced by `.fixtures.ron`; with no document, the start screen opens.

mod app_view;
mod bindings;
mod design;
mod details;
mod editor;
mod gallery;
mod inspector;
mod limits;
pub mod log;
mod node_panel;
mod pickers;
mod placement;
mod recent;
mod recovery;
mod save;
mod start;
mod template;
mod widgets;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gpui::{
    AnyWindowHandle, App, AppContext, AssetSource, Bounds, Context, KeyBinding, Render,
    TitlebarOptions, Window, WindowBounds, WindowDecorations, WindowOptions, px, size,
};
use gpui_platform::application;

/// The GPUI the editor draws with; a launcher's adapters and the project's components must
/// use this same version, or their elements are a different type.
pub use gpui;
pub use shitae_doc::{PropType, Value};
pub use shitae_render::{ComponentFn, ComponentRegistry, ShitaeTheme, take_argument};

use crate::editor::{Editor, Open, Redo, Save, Undo};
pub use crate::log::{json_line, log_event};
use crate::recent::{remember_recent, state_dir};
use crate::recovery::RecoveryFile;
use crate::start::open_start;

/// The examples file of a document: `view.shitae` has `view.fixtures.ron` beside it.
pub fn fixtures_beside(document: &Path) -> Result<PathBuf, String> {
    let stem = document
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".shitae"))
        .ok_or_else(|| format!("{} is not a .shitae design", document.display()))?;
    Ok(document.with_file_name(format!("{stem}.fixtures.ron")))
}

/// The document and fixtures named in `args`; `None` when none was, as from the menu.
fn paths(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<Option<(PathBuf, PathBuf)>, String> {
    let Some(document) = args.next().map(PathBuf::from) else {
        return Ok(None);
    };
    let fixtures = match args.next() {
        Some(path) => PathBuf::from(path),
        None => fixtures_beside(&document)?,
    };
    Ok(Some((document, fixtures)))
}

/// Where unsaved edits are kept; `None`, and said in the log, when there is no place for them.
fn recovery_file(document: &Path) -> Option<RecoveryFile> {
    let found = state_dir()
        .ok_or("no XDG_STATE_HOME and no home directory".to_owned())
        .and_then(|dir| RecoveryFile::new(&dir, document).map_err(|error| error.to_string()));
    found
        .inspect_err(|error| log_event("recovery_off", &[("error", error.clone())]))
        .ok()
}

/// Opens one window; closes `replaces` once it is there, so the app never runs out of them.
fn open_window<V: Render>(
    (width, height): (f32, f32),
    title: &str,
    replaces: Option<AnyWindowHandle>,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let opening = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(title.to_owned().into()),
                ..Default::default()
            }),
            // The desktop file's name, so the taskbar shows its icon.
            app_id: Some("shitae".to_owned()),
            window_decorations: Some(WindowDecorations::Server),
            ..Default::default()
        },
        move |window, cx| cx.new(|cx| build(window, cx)),
    );
    cx.spawn(async move |cx| match opening.await {
        Ok(_) => {
            if let Some(old) = replaces
                && let Err(error) = old.update(cx, |_, window, _| window.remove_window())
            {
                log_event("close_window_failed", &[("error", format!("{error:#}"))]);
            }
        }
        Err(error) => {
            log_event("open_window_failed", &[("error", format!("{error:#}"))]);
            if replaces.is_none() {
                cx.update(|cx| cx.quit());
            }
        }
    })
    .detach();
}

/// Opens the editor on a document and its fixtures, in place of the window `replaces`.
fn open_editor(
    (document, fixtures): (PathBuf, PathBuf),
    components: ComponentRegistry,
    theme: ShitaeTheme,
    replaces: Option<AnyWindowHandle>,
    cx: &mut App,
) {
    log_event(
        "open",
        &[
            ("document", document.display().to_string()),
            ("fixtures", fixtures.display().to_string()),
        ],
    );
    if document.is_file()
        && let Some(dir) = state_dir()
        && let Err(error) = remember_recent(&dir, &document)
    {
        log_event("recent_failed", &[("error", error.to_string())]);
    }
    let recovery = recovery_file(&document);
    let name = document.file_name().unwrap_or_default().to_string_lossy();
    let title = format!("{name} — Shitae");
    open_window((1400., 900.), &title, replaces, cx, move |window, cx| {
        Editor::new(document, fixtures, components, theme, recovery, window, cx)
    });
}

/// Opens the editor on the document named in `args` (program name excluded), or the start
/// screen when there is none, and runs until the last window closes.
pub fn run(
    args: impl Iterator<Item = std::ffi::OsString>,
    components: ComponentRegistry,
) -> ExitCode {
    run_with(args, (), components, |_| Ok(ShitaeTheme::dark()))
}

/// `run` for a project with a design system of its own: `assets` serves its icons and fonts,
/// and `set_up` prepares what its components read from the app (globals, fonts) before the
/// window opens, then returns the tokens documents may name.
pub fn run_with(
    args: impl Iterator<Item = std::ffi::OsString>,
    assets: impl AssetSource,
    components: ComponentRegistry,
    set_up: impl FnOnce(&mut App) -> Result<ShitaeTheme, String> + 'static,
) -> ExitCode {
    let opening = paths(args);
    log_event(
        "start",
        &[
            ("version", env!("CARGO_PKG_VERSION").to_owned()),
            (
                "components",
                components.names().collect::<Vec<_>>().join(","),
            ),
        ],
    );
    application().with_assets(assets).run(move |cx: &mut App| {
        let theme = match set_up(cx) {
            Ok(theme) => theme,
            Err(error) => {
                log_event("set_up_failed", &[("error", error)]);
                cx.quit();
                return;
            }
        };
        cx.bind_keys([
            KeyBinding::new("ctrl-z", Undo, None),
            KeyBinding::new("ctrl-shift-z", Redo, None),
            KeyBinding::new("ctrl-s", Save, None),
            KeyBinding::new("ctrl-o", Open, None),
        ]);
        match opening {
            Ok(Some(paths)) => open_editor(paths, components, theme, None, cx),
            Ok(None) => open_start(None, components, theme, cx),
            // Started from a menu or a file manager, stderr is seen by nobody.
            Err(problem) => {
                log_event("open_failed", &[("error", problem.clone())]);
                open_start(Some(problem), components, theme, cx);
            }
        }
        cx.activate(true);
    });
    ExitCode::SUCCESS
}
