# Unsaved edits survive the editor: proof

Run 2026-12-19 by [`scripts/recovery-proof.sh`](../../../scripts/recovery-proof.sh) on a private
Xvfb display, with a copy of the example project. Result: [`results.txt`](results.txt), 17 of 17.

**What it does.** Every edit is written to `$XDG_STATE_HOME/shitae/recovery/` (default
`~/.local/state`) before the window redraws. The next start offers those edits
(`offered.png`); a save removes them.

| Case | Proven by |
|---|---|
| The editor is killed (`kill -9`) | the document is untouched, the edits are offered, Restore and save put them in the file |
| A Rust component panics while an edit is drawn | the editor ends (`app-3.log`), and **that** edit is offered next time |
| The file changed in the meantime | the offer says so (`offered-outdated.png`); Discard leaves the file alone |
| The document moved to another folder | the edits are offered there, and kept once, under the new path |
| An edit while the offer is open | refused, so it cannot overwrite the kept edits (`edit-refused.png`) |

**Why it asks instead of restoring by itself:** if drawing the edits is what ended the editor,
restoring them at start would end it again, every time.

**Not covered**

- A power cut: the file is renamed into place but not forced to disk (`fsync`).
- Text still being typed in a field: it becomes an edit only on Enter.
- Two editors open on one document share one recovery file, so the last edit wins.
