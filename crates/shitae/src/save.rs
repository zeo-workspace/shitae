//! Writing the document and its fixtures back to disk, comments included.

use std::time::Instant;

use gpui::{Context, Window};
use shitae_doc::edit::write_atomically;

use crate::editor::{Editor, Save, modified};
use crate::log::log_event;

impl Editor {
    /// Writes the fixtures only when a props edit changed them, so a hand-formatted file is
    /// left as it was by every other save.
    fn save_fixtures(&self) -> Result<(), String> {
        let Some(fixtures) = &self.fixtures else {
            return Ok(());
        };
        if self.fixtures_saved.as_ref() == Some(fixtures) {
            return Ok(());
        }
        let text = match &self.fixtures_loaded {
            Some((loaded, text)) if loaded == fixtures => text.clone(),
            Some((_, text)) => fixtures
                .to_ron_keeping(text)
                .map_err(|error| error.to_string())?,
            None => fixtures.to_ron().map_err(|error| error.to_string())?,
        };
        write_atomically(&self.fixtures_path, &text)
            .map_err(|error| format!("{}: {error}", self.fixtures_path.display()))
    }

    pub fn save(&mut self, _: &Save, _: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = &self.document else {
            return;
        };
        let started = Instant::now();
        let written = document
            .to_ron_keeping(&self.document_loaded)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                write_atomically(&self.document_path, &text)
                    .map(|()| text.len())
                    .map_err(|error| format!("{}: {error}", self.document_path.display()))
            })
            .and_then(|bytes| self.save_fixtures().map(|()| bytes));
        match written {
            Ok(bytes) => {
                self.fixtures_saved = self.fixtures.clone();
                self.dirty = false;
                self.conflict = false;
                self.stamps = (modified(&self.document_path), modified(&self.fixtures_path));
                self.forget_recovery();
                self.notice = Some("Saved".to_owned());
                log_event(
                    "save",
                    &[
                        ("document", self.document_path.display().to_string()),
                        ("bytes", bytes.to_string()),
                        ("ms", started.elapsed().as_millis().to_string()),
                    ],
                );
            }
            Err(error) => {
                log_event("save_failed", &[("error", error.clone())]);
                self.notice = Some(format!("Not saved: {error}"));
            }
        }
        cx.notify();
    }
}
