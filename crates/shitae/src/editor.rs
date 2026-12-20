//! The editor's state and everything that changes it: commands, undo/redo and the file
//! watch. Saving lives in `save.rs`; drawing lives in `design.rs`, `inspector.rs` and `gallery.rs`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use gpui::{Context, FocusHandle, KeyDownEvent, Window, actions};
use shitae_doc::typed_text::typed_content;
use shitae_doc::{
    Content, Document, EditCommand, EditHistory, FixtureSet, Kind, Value, apply_command,
    check_document,
};
use shitae_render::{ComponentRegistry, DragPayload, ScrollPositions, ShitaeTheme};

use crate::log::log_event;
use crate::pickers::StyleTarget;
use crate::placement::{DropAt, drop_command};
use crate::recovery::{RecoveredEdits, RecoveryFile};

actions!(shitae, [Undo, Redo, Save, Open]);

/// How often the files are checked for changes made by another program.
const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// What a one-line text edit changes when it is applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextTarget {
    Name(String),
    Text(String),
    Prop(String),
}

pub struct TextEdit {
    pub target: TextTarget,
    pub buffer: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Design,
    States,
    Bindings,
}

pub struct Editor {
    pub document_path: PathBuf,
    pub fixtures_path: PathBuf,
    pub document: Option<Document>,
    pub fixtures: Option<FixtureSet>,
    /// Diagnostics, fixture mismatches, unknown tokens: shown, never fatal.
    pub warnings: Vec<String>,
    /// The last failed load; the last good document stays meanwhile.
    pub load_error: Option<String>,
    /// The outcome of the last action the designer took (a refused edit, a save).
    pub notice: Option<String>,
    /// The document and fixtures before each edit: a props edit changes both.
    pub history: EditHistory<(Document, Option<FixtureSet>)>,
    /// The fixtures as last read or written, so a save rewrites them only if an edit did.
    pub fixtures_saved: Option<FixtureSet>,
    /// The document file as last read from disk: a save takes its comments from here. Not
    /// replaced by a save, so undoing a deletion after one brings the comments back too.
    pub document_loaded: String,
    /// The fixtures file as read from disk, text included: when an undo brings the fixtures
    /// back to it, a save writes that text, so its comments and layout survive.
    pub fixtures_loaded: Option<(FixtureSet, String)>,
    /// Edits not yet saved.
    pub dirty: bool,
    /// The file changed on disk while there were unsaved edits; ours are kept.
    pub conflict: bool,
    pub selected: Option<String>,
    /// During a canvas drag: the innermost node under the pointer, its area, and the pointer
    /// position it was measured at.
    pub drop_hover: Option<(String, f32, (f32, f32))>,
    /// Where the scrolling nodes of the canvas are scrolled to.
    pub canvas_scroll: ScrollPositions,
    /// Which style of the selection the inspector edits.
    pub style_target: StyleTarget,
    /// The text field being typed into, if any; keys go there instead of to shortcuts.
    pub editing: Option<TextEdit>,
    pub fixture_index: usize,
    pub mode: Mode,
    pub theme: ShitaeTheme,
    /// The project's Rust components when a launcher runs Shitae; empty otherwise.
    pub components: ComponentRegistry,
    pub focus: FocusHandle,
    /// Where unsaved edits are kept; `None` when there is no place for them.
    pub(crate) recovery: Option<RecoveryFile>,
    /// Edits of an earlier run, until restored or discarded; edits are refused meanwhile,
    /// because the first one would overwrite them.
    pub(crate) recovered: Option<RecoveredEdits>,
    pub(crate) stamps: (Option<SystemTime>, Option<SystemTime>),
}

pub(crate) fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// A design without examples is drawn with one that has no values; nothing is written for it.
fn read_fixtures(path: &Path) -> Result<String, String> {
    match path.try_exists() {
        Ok(false) => Ok(FixtureSet::STARTER.to_owned()),
        _ => read(path),
    }
}

impl Editor {
    /// Another design, in a window of its own: this one stays, unsaved edits included.
    pub fn open_another(&mut self, _: &Open, _: &mut Window, cx: &mut Context<Self>) {
        crate::start::open_start(None, self.components.clone(), self.theme.clone(), cx);
    }

    pub fn new(
        document_path: PathBuf,
        fixtures_path: PathBuf,
        components: ComponentRegistry,
        theme: ShitaeTheme,
        recovery: Option<RecoveryFile>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut editor = Editor {
            document_path,
            fixtures_path,
            document: None,
            fixtures: None,
            warnings: Vec::new(),
            load_error: None,
            notice: None,
            history: EditHistory::default(),
            fixtures_saved: None,
            document_loaded: String::new(),
            fixtures_loaded: None,
            dirty: false,
            conflict: false,
            selected: None,
            editing: None,
            style_target: StyleTarget::Base,
            drop_hover: None,
            canvas_scroll: ScrollPositions::default(),
            fixture_index: 0,
            mode: Mode::Design,
            theme,
            components,
            focus,
            recovery,
            recovered: None,
            stamps: (None, None),
        };
        editor.load("load");
        editor.find_recovered();
        editor.selected = editor.document.as_ref().map(|doc| doc.root.id.clone());
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL_INTERVAL).await;
                let open = this.update(cx, |editor, cx| {
                    if editor.files_changed() {
                        editor.load("reload");
                        cx.notify();
                    }
                });
                if open.is_err() {
                    break;
                }
            }
        })
        .detach();
        editor
    }

    fn files_changed(&self) -> bool {
        (modified(&self.document_path), modified(&self.fixtures_path)) != self.stamps
    }

    /// Reads both files. With unsaved edits, an outside change to the document is not
    /// applied: it is flagged as a conflict, and the next save overwrites it.
    fn load(&mut self, event: &str) {
        self.stamps = (modified(&self.document_path), modified(&self.fixtures_path));
        let started = Instant::now();
        let loaded = read(&self.document_path)
            .and_then(|text| {
                let document = Document::from_ron(&text)
                    .map_err(|error| format!("{}: {error}", self.document_path.display()))?;
                Ok((document, text))
            })
            .and_then(|(document, source)| {
                let text = read_fixtures(&self.fixtures_path)?;
                let fixtures = FixtureSet::from_ron(&text)
                    .map_err(|error| format!("{}: {error}", self.fixtures_path.display()))?;
                Ok((document, source, fixtures, text))
            });
        match loaded {
            Ok((document, source, fixtures, text)) => {
                let changed = self.document.as_ref() != Some(&document)
                    || self.fixtures_saved.as_ref() != Some(&fixtures);
                if !changed {
                    // Only comments or layout differ: nothing to redraw, but a save must
                    // carry the comments the files have now.
                    self.document_loaded = source;
                    self.fixtures_loaded = Some((fixtures, text));
                } else if self.dirty {
                    self.conflict = true;
                    log_event("external_change_kept_ours", &[]);
                } else {
                    if self.document.is_some() {
                        self.history.clear();
                    }
                    self.document = Some(document);
                    self.document_loaded = source;
                    self.fixtures = Some(fixtures.clone());
                    self.fixtures_saved = Some(fixtures.clone());
                    self.fixtures_loaded = Some((fixtures, text));
                }
                self.load_error = None;
                self.refresh_warnings();
                log_event(
                    event,
                    &[
                        ("document", self.document_path.display().to_string()),
                        ("warnings", self.warnings.len().to_string()),
                        ("ms", started.elapsed().as_millis().to_string()),
                    ],
                );
            }
            Err(error) => {
                log_event(&format!("{event}_failed"), &[("error", error.clone())]);
                self.load_error = Some(error);
            }
        }
    }

    pub(crate) fn refresh_warnings(&mut self) {
        let Some(document) = &self.document else {
            self.warnings.clear();
            return;
        };
        let mut warnings: Vec<String> = check_document(document)
            .iter()
            .map(ToString::to_string)
            .collect();
        if let Some(fixtures) = &self.fixtures {
            for fixture in &fixtures.fixtures {
                warnings.extend(fixture.mismatches(&document.props));
            }
        }
        for token in self.theme.unknown_tokens(document) {
            warnings.push(format!("unknown theme token `{token}`"));
        }
        self.warnings = warnings;
    }

    /// The props of the fixture the Design canvas shows.
    pub fn canvas_props(&self) -> Option<(String, Value)> {
        let document = self.document.as_ref()?;
        let fixtures = self.fixtures.as_ref()?;
        let fixture = fixtures
            .fixtures
            .get(self.fixture_index)
            .or_else(|| fixtures.fixtures.first())?;
        Some((fixture.name.clone(), fixture.bound_props(&document.props)))
    }

    /// Applies `command`; `false` when it was refused (the notice says why).
    pub fn run(&mut self, command: EditCommand, cx: &mut Context<Self>) -> bool {
        let Some(document) = &self.document else {
            return false;
        };
        if self.recovered.is_some() {
            self.notice = Some("Restore or discard the unsaved edits first".to_owned());
            cx.notify();
            return false;
        }
        match apply_command(document, &command) {
            Ok(next) => {
                self.history
                    .record((document.clone(), self.fixtures.clone()));
                if let Some(fixtures) = &mut self.fixtures {
                    fixtures.follow_prop_edit(&command);
                }
                self.document = Some(next);
                self.dirty = true;
                self.notice = None;
                self.keep_unsaved();
                if let EditCommand::Delete { node } = &command
                    && self.selected.as_deref() == Some(node.as_str())
                {
                    self.selected = None;
                }
                self.refresh_warnings();
                cx.notify();
                true
            }
            Err(error) => {
                log_event("edit_refused", &[("error", error.to_string())]);
                self.notice = Some(format!("Not applied: {error}"));
                cx.notify();
                false
            }
        }
    }

    pub fn select(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.editing = None;
        if id != self.selected {
            self.style_target = StyleTarget::Base;
        }
        self.selected = id;
        cx.notify();
    }

    /// The style the inspector edits on `node`; the base if its variant is gone (an undo can
    /// remove it).
    pub fn style_target_of(&self, node: &shitae_doc::Node) -> StyleTarget {
        match self.style_target {
            StyleTarget::Variant(index) if index >= node.variants.len() => StyleTarget::Base,
            target => target,
        }
    }

    pub fn begin_text_edit(
        &mut self,
        target: TextTarget,
        initial: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        self.editing = Some(TextEdit {
            target,
            buffer: initial,
        });
        cx.notify();
    }

    /// The command a finished text edit turns into; a text node keeps literal vs bound.
    fn text_command(&self, edit: TextEdit) -> Option<EditCommand> {
        match edit.target {
            TextTarget::Name(node) => Some(EditCommand::Rename {
                node,
                name: edit.buffer,
            }),
            TextTarget::Prop(from) => Some(EditCommand::RenameProp {
                from,
                to: edit.buffer,
            }),
            TextTarget::Text(node) => {
                let document = self.document.as_ref()?;
                let current = document.nodes().into_iter().find(|n| n.id == node)?;
                let content = match &current.kind {
                    Kind::Text(Content::Bind(_)) => typed_content(document, &node, &edit.buffer),
                    _ => Content::Literal(edit.buffer),
                };
                Some(EditCommand::SetKind {
                    node,
                    kind: Kind::Text(content),
                })
            }
        }
    }

    /// Typing into the open text field. Shortcuts still fire through actions, which GPUI
    /// dispatches before this handler sees a keystroke they match.
    pub fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.editing.as_mut() else {
            return;
        };
        let keystroke = &event.keystroke;
        if keystroke.modifiers.control || keystroke.modifiers.alt || keystroke.modifiers.platform {
            return;
        }
        match keystroke.key.as_str() {
            "enter" => {
                if let Some(edit) = self.editing.take()
                    && let Some(command) = self.text_command(edit)
                {
                    self.run(command, cx);
                }
            }
            "escape" => self.editing = None,
            "backspace" => {
                edit.buffer.pop();
            }
            _ => match &keystroke.key_char {
                Some(typed) => edit.buffer.push_str(typed),
                None => return,
            },
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// One canvas node under the pointer during a drag. Every node under it reports for the
    /// same position; the smallest wins, so the mark sits on what a drop would hit.
    pub fn drag_hover(&mut self, id: &str, area: f32, at: (f32, f32), cx: &mut Context<Self>) {
        let keep =
            matches!(&self.drop_hover, Some((_, best, seen)) if *seen == at && *best <= area);
        if keep {
            return;
        }
        let changed = self
            .drop_hover
            .as_ref()
            .map(|(current, _, _)| current.as_str())
            != Some(id);
        self.drop_hover = Some((id.to_owned(), area, at));
        if changed {
            cx.notify();
        }
    }

    pub fn clear_drop_hover(&mut self, cx: &mut Context<Self>) {
        if self.drop_hover.take().is_some() {
            cx.notify();
        }
    }

    /// A drop at `at` relative to `target`: a move, or an insert; the dropped node ends up
    /// selected. Refusals land in the notice, like any refused edit.
    pub fn drop_payload(
        &mut self,
        payload: &DragPayload,
        target: &str,
        at: DropAt,
        cx: &mut Context<Self>,
    ) {
        self.drop_hover = None;
        let Some(document) = &self.document else {
            return;
        };
        match drop_command(document, payload, target, at) {
            Ok(Some(command)) => {
                let dropped = match &command {
                    EditCommand::Insert { node, .. } => Some(node.id.clone()),
                    EditCommand::Move { node, .. } => Some(node.clone()),
                    _ => None,
                };
                log_event(
                    "drop",
                    &[("target", target.to_owned()), ("at", format!("{at:?}"))],
                );
                if self.run(command, cx) {
                    self.selected = dropped;
                }
            }
            Ok(None) => {}
            Err(message) => {
                self.notice = Some(format!("Not applied: {message}"));
                cx.notify();
            }
        }
    }

    pub fn undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        self.step_history(true, cx);
    }

    pub fn redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        self.step_history(false, cx);
    }

    fn step_history(&mut self, back: bool, cx: &mut Context<Self>) {
        let Some(document) = self.document.take() else {
            return;
        };
        let current = (document, self.fixtures.take());
        let stepped = if back {
            self.history.undo(current.clone())
        } else {
            self.history.redo(current.clone())
        };
        let moved = stepped.is_some();
        let (document, fixtures) = stepped.unwrap_or(current);
        self.document = Some(document);
        self.fixtures = fixtures;
        if !moved {
            return;
        }
        self.dirty = true;
        self.keep_unsaved();
        self.refresh_warnings();
        cx.notify();
    }
}
