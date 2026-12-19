# M2 — the editor: proof

Run 2026-12-18 by [`scripts/m2-proof.sh`](../../../scripts/m2-proof.sh) on a private Xvfb
display (`:89`), driven by `xdotool`, the app started with an allowlisted environment. It
edits a temp copy of `examples/question_card.shitae`, never the example itself.

Rerun the same day after M4 changed the layer rows' height: the click coordinates were
updated and the script now also asserts each of its three edits (the screenshots show M4's
Bindings tab).

**Verdict: done, with the gaps listed below.** The inspector, the layers tree, undo/redo and
save work end to end through the real window, and a save is byte-stable.

| Check | Result | Evidence |
|---|---|---|
| Select a layer, step its gap, cycle its background, rename it, save | the file changes in exactly those three fields (6 diff lines), nothing else moves | `edits.diff`, `edited.png` |
| A save round-trips byte-stably | undo ×3 then save gives the first save back byte for byte (10712 bytes); redo ×3 then save gives the edited file back byte for byte | `results.txt`, four `save` events in `app.log` |
| The inspector scrolls to its last section | Text (size, weight, color) reachable | `inspector-scrolled.png` |
| An unsaved edit shows in every state | the States tab draws all six fixtures from the in-memory document | `states-after-redo.png` |
| The app stays up | alive at the end | `results.txt` |

Also run the same day, all green:

- `cargo test --workspace` — 17 tests (M1's 12, plus: `set_style` replaces the op of the
  same kind; undo/redo; move and delete; edits that would break the document — a moved
  node leaving its loop variable's scope, a node moved into its own subtree, a duplicate
  id, deleting the root — are refused; a save round-trips byte for byte and leaves no temp
  file).
- `cargo clippy --workspace --all-targets`, `cargo fmt --check`, `shellcheck` + `shfmt`.
- `gitleaks dir` on `crates/`, `scripts/`, this directory: no leaks. No dependency added,
  `Cargo.lock` unchanged since M1's audit.

## What mockup 01 shows that M2 does not edit

Named so the gap reads as a gap, not as covered:

- **Margin** and **Align: Stretch** — not in the style-op table yet; they arrive with the
  ops M3's generator needs.
- **Repeat → Item** (a Rust component per row) and **Selected** (a variant condition) —
  editing `when` and variant expressions is M4's binding flow; M2 shows them read-only and
  edits only *for each* (over list-typed props) and nothing else of the binding.
- **Drag to move** — M4. M2 moves with *Move up/down* and inserts with the palette.
- **The code pane** — M3.
- **Text fields** are a minimal one-line editor (type, Backspace, Enter applies, Escape
  cancels); no cursor movement or selection yet.

## Known behaviour

- A save writes the canonical form: hand formatting is dropped. Comments are kept since
  2026-12-19, each beside the item it described; the run of that day adds one to the edited
  layer and finds all three comment lines in both saves (`results.txt`).
- With unsaved edits, a change made to the file by another program is not loaded; the bar
  says so, and the next save overwrites it (`external_change_kept_ours` in the log).
- Click coordinates in the script match the 1400×900 layout of this run; a layout change
  moves them.
