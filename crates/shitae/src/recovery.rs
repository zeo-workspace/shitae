//! Unsaved edits that survive the editor: written after every edit, offered at the next
//! start, removed by a save. Nothing catches a panic in a project's Rust component, so one
//! ends the editor; this is what keeps the work.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, rgb};
use shitae_doc::recovery::{
    RecoveryRecord, read_recovery, recovery_path, remove_recovery, write_recovery,
};
use shitae_doc::{Document, FixtureSet};

use crate::editor::Editor;
use crate::log::log_event;
use crate::widgets::{EditorHandler, LINE, PENCIL_SOFT, button};

/// Edits a previous run left unsaved, waiting for the designer's answer.
pub struct RecoveredEdits {
    document: Document,
    fixtures: Option<FixtureSet>,
    written: SystemTime,
    /// The files changed after these edits were made on them.
    outdated: bool,
}

/// Where one document's unsaved edits go.
pub struct RecoveryFile {
    file: PathBuf,
    /// Absolute, so the same document is found from any working directory.
    document: PathBuf,
}

impl RecoveryFile {
    /// `state_dir` is `$XDG_STATE_HOME`, or its default under the home directory.
    pub fn new(state_dir: &Path, document: &Path) -> std::io::Result<Self> {
        let document =
            std::fs::canonicalize(document).or_else(|_| std::path::absolute(document))?;
        Ok(RecoveryFile {
            file: recovery_path(state_dir, &document),
            document,
        })
    }
}

fn parse(record: &RecoveryRecord) -> Result<(Document, Option<FixtureSet>), String> {
    let document = Document::from_ron(&record.document).map_err(|error| error.to_string())?;
    let fixtures = record
        .fixtures
        .as_deref()
        .map(FixtureSet::from_ron)
        .transpose()
        .map_err(|error| error.to_string())?;
    Ok((document, fixtures))
}

fn age(written: SystemTime) -> String {
    let minutes = written
        .elapsed()
        .map_or(0, |elapsed| elapsed.as_secs() / 60);
    match minutes {
        0 => "less than a minute ago".to_owned(),
        1..60 => format!("{minutes} min ago"),
        60..2880 => format!("{} h ago", minutes / 60),
        _ => format!("{} days ago", minutes / 1440),
    }
}

impl Editor {
    /// Looks for edits a previous run left. They are offered, never applied by themselves:
    /// if drawing them is what ended that run, applying them would end this one too.
    pub(crate) fn find_recovered(&mut self) {
        let Some(recovery) = &self.recovery else {
            return;
        };
        let found = read_recovery(&recovery.file, &recovery.document)
            .map_err(|error| error.to_string())
            .and_then(|record| {
                record
                    .map(|record| parse(&record).map(|parsed| (record, parsed)))
                    .transpose()
            });
        match found {
            Ok(None) => {}
            Ok(Some((record, (document, fixtures)))) => {
                if self.document.as_ref() == Some(&document) && self.fixtures == fixtures {
                    self.forget_recovery();
                    return;
                }
                log_event("recovery_found", &[]);
                self.recovered = Some(RecoveredEdits {
                    document,
                    fixtures,
                    written: record.written,
                    outdated: record.conflict
                        || record.stamps != self.stamps
                        || self.load_error.is_some(),
                });
            }
            Err(error) => {
                // Moved aside, not left in place: the next edit would overwrite it.
                let aside = recovery.file.with_extension("ron.unreadable");
                let moved = std::fs::rename(&recovery.file, &aside);
                log_event(
                    "recovery_unreadable",
                    &[("error", error), ("moved", moved.is_ok().to_string())],
                );
                self.notice = Some(format!(
                    "Unsaved edits were found but not readable: {}",
                    aside.display()
                ));
            }
        }
    }

    /// Writes the unsaved edits. Called before the window redraws, so the edit that makes a
    /// component panic is kept too.
    pub(crate) fn keep_unsaved(&mut self) {
        let (Some(recovery), Some(document), None) =
            (&self.recovery, &self.document, &self.recovered)
        else {
            return;
        };
        let written = document
            .to_ron()
            .map_err(|error| error.to_string())
            .and_then(|document| {
                let fixtures = self.fixtures.as_ref().map(FixtureSet::to_ron).transpose();
                Ok((document, fixtures.map_err(|error| error.to_string())?))
            })
            .and_then(|(document, fixtures)| {
                let record = RecoveryRecord {
                    path: recovery.document.clone(),
                    written: SystemTime::now(),
                    stamps: self.stamps,
                    conflict: self.conflict,
                    document,
                    fixtures,
                };
                write_recovery(&recovery.file, &record).map_err(|error| error.to_string())
            });
        if let Err(error) = written {
            log_event("recovery_write_failed", &[("error", error.clone())]);
            self.notice = Some(format!("Unsaved edits are not being backed up: {error}"));
        }
    }

    /// Removes the kept edits: they are saved, or the designer discarded them.
    pub(crate) fn forget_recovery(&mut self) {
        if self.recovered.is_some() {
            return;
        }
        if let Some(recovery) = &self.recovery
            && let Err(error) = remove_recovery(&recovery.file)
        {
            log_event("recovery_remove_failed", &[("error", error.to_string())]);
        }
    }

    /// Puts the edits back as one step, so undo returns to the file's own document.
    fn restore_recovered(&mut self, cx: &mut Context<Self>) {
        let Some(recovered) = self.recovered.take() else {
            return;
        };
        if let Some(document) = self.document.take() {
            self.history.record((document, self.fixtures.take()));
        }
        self.select_root_of(&recovered.document);
        self.document = Some(recovered.document);
        self.fixtures = recovered.fixtures;
        self.dirty = true;
        self.conflict = recovered.outdated;
        self.keep_unsaved();
        self.refresh_warnings();
        log_event("recovery_restored", &[]);
        cx.notify();
    }

    fn select_root_of(&mut self, document: &Document) {
        self.selected = Some(document.root.id.clone());
        self.style_target = None;
        self.editing = None;
    }

    fn discard_recovered(&mut self, cx: &mut Context<Self>) {
        self.recovered = None;
        self.forget_recovery();
        log_event("recovery_discarded", &[]);
        cx.notify();
    }
}

/// The question at the top of the window while recovered edits wait for an answer.
pub fn recovery_banner(editor: &Editor, cx: &mut Context<Editor>) -> Option<AnyElement> {
    let recovered = editor.recovered.as_ref()?;
    let mut text = format!(
        "Shitae closed with unsaved edits, {}.",
        age(recovered.written)
    );
    if recovered.outdated {
        text.push_str(" The file changed since; saving them would overwrite that change.");
    }
    let restore: EditorHandler = Box::new(|editor, _, cx| editor.restore_recovered(cx));
    let discard: EditorHandler = Box::new(|editor, _, cx| editor.discard_recovered(cx));
    Some(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .px_3()
            .py_1()
            .text_xs()
            .bg(rgb(PENCIL_SOFT))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(button(
                "recovery-restore",
                "Restore",
                true,
                Some(restore),
                cx,
            ))
            .child(button(
                "recovery-discard",
                "Discard",
                false,
                Some(discard),
                cx,
            ))
            // After the buttons: its length must not move them.
            .child(SharedString::from(text))
            .into_any_element(),
    )
}
