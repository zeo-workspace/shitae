//! Shitae as a library: the editor window, so a project launcher (`shitae launch`) can run
//! it with the project's Rust components linked in. The `shitae` binary is the same window
//! with no components.
//!
//! Arguments: `<view.shitae> [<view.fixtures.ron>]` — the fixtures default to the document's
//! path with `.shitae` replaced by `.fixtures.ron`.

mod app_view;
mod bindings;
mod design;
mod editor;
mod gallery;
mod inspector;
pub mod log;
mod node_panel;
mod pickers;
mod placement;
mod recovery;
mod save;
mod widgets;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gpui::{
    App, AppContext, AssetSource, Bounds, KeyBinding, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::application;

/// The GPUI the editor draws with; a launcher's adapters and the project's components must
/// use this same version, or their elements are a different type.
pub use gpui;
pub use shitae_doc::{PropType, Value};
pub use shitae_render::{ComponentFn, ComponentRegistry, ShitaeTheme, take_argument};

use crate::editor::{Editor, Redo, Save, Undo};
pub use crate::log::log_event;
use crate::recovery::RecoveryFile;

fn paths(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<(PathBuf, PathBuf), String> {
    let document = args
        .next()
        .map(PathBuf::from)
        .ok_or("usage: shitae <view.shitae> [<view.fixtures.ron>]")?;
    let fixtures = match args.next() {
        Some(path) => PathBuf::from(path),
        None => {
            let stem = document
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(".shitae"))
                .ok_or("the document must end in .shitae (or pass the fixtures path)")?;
            document.with_file_name(format!("{stem}.fixtures.ron"))
        }
    };
    Ok((document, fixtures))
}

/// Where unsaved edits are kept; `None`, and said in the log, when there is no place for them.
fn recovery_file(document: &Path) -> Option<RecoveryFile> {
    let state_dir = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".local/state")));
    let found = state_dir
        .ok_or("no XDG_STATE_HOME and no home directory".to_owned())
        .and_then(|dir| RecoveryFile::new(&dir, document).map_err(|error| error.to_string()));
    found
        .inspect_err(|error| log_event("recovery_off", &[("error", error.clone())]))
        .ok()
}

/// Opens the editor on the document named in `args` (program name excluded) and runs until
/// its window closes.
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
    let (document, fixtures) = match paths(args) {
        Ok(paths) => paths,
        Err(message) => {
            log_event("start_failed", &[("error", message.to_owned())]);
            return ExitCode::from(2);
        }
    };
    log_event(
        "start",
        &[
            ("version", env!("CARGO_PKG_VERSION").to_owned()),
            ("document", document.display().to_string()),
            ("fixtures", fixtures.display().to_string()),
            (
                "components",
                components.names().collect::<Vec<_>>().join(","),
            ),
        ],
    );
    let recovery = recovery_file(&document);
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
        ]);
        let bounds = Bounds::centered(None, size(px(1400.), px(900.)), cx);
        let opening = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| {
                cx.new(|cx| {
                    Editor::new(document, fixtures, components, theme, recovery, window, cx)
                })
            },
        );
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                log_event("open_window_failed", &[("error", format!("{error:#}"))]);
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
    ExitCode::SUCCESS
}
