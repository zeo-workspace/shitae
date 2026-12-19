# M4 — drag-and-drop and bindings: proof

Run 2026-12-18 by [`scripts/m4-proof.sh`](../../../scripts/m4-proof.sh) on a private Xvfb
display (`:89`), driven by `xdotool` (press, move in steps, release), the app started with
an allowlisted environment, on a temp copy of the example.

**Verdict: done, with the gaps listed below.** Drops reorder and reparent the flex tree from
the layers tree, the palette and the canvas; the Bindings tab (mockup 03) binds a text and a
condition from type-checked options only; the result still generates Rust, and undo brings
the first save back byte for byte.

| Check (read back from the saved file) | Result | Evidence |
|---|---|---|
| Layers tree: `answer` dropped on the strip above `skip` | the footer reads answer, skip | `tree-B.txt`, `layers-after-drops.png` |
| Palette: Text dropped on the `footer` layer | `text-1` inserted inside the footer (an id the document did not use) | `tree-B.txt` |
| Canvas: the kicker text dropped on the title | the kicker leaves the header for the root, right after the title (a text node never takes children) | `tree-B.txt`, `canvas-after-drop.png` |
| Bindings: the title bound to `props.options[props.selected].label`, shown when `!props.answered` | both in the file; the Props panel greys `title` at once, since nothing reads it any more | `bindings.png`, `edits.diff` |
| The edited document still generates Rust | `shitae-gen` exit 0 | `results.txt` |
| Undo ×5 + save | the first save, byte for byte | `results.txt`, `app.log` (3 `drop`, 3 `save`) |

Also run the same day, all green:

- `cargo test --workspace` — 27 tests; new: `when`/variant commands (a non-bool condition
  is refused); a drop into a text node is refused; only type-checked bindings are offered,
  loop names only inside their loop; unused props; drop placement (inside, after, before, the
  index shift of a same-parent move, a node onto itself, nothing beside the root, a fresh
  id on insert).
- `cargo clippy --workspace --all-targets`, `cargo fmt --check`, `shellcheck` + `shfmt`.
- The M2 proof and the M3 equivalence test, rerun after the change: green.
- `gitleaks dir` on `crates/`, `scripts/`, this directory: no leaks. No dependency added.

## Found by running it

- **A marker that appears moves what is beside it.** On the first edit, "● unsaved" showed
  up before the mode tabs and pushed them right, so a scripted click meant for Bindings hit
  States. The marker now sits after the tabs. Same class of defect as M2's save banner.
- **The M2 proof could pass while editing the wrong layer.** The new drop strips changed the
  layer rows' height; the M2 click landed on another layer and the proof still passed,
  because it only compared undo/redo round trips. It now also asserts the three edits it
  makes, and its coordinates were updated (evidence regenerated).
- **Dropping on a container goes inside it**, so "after the last child" had no target.
  Each container now closes its children with a strip that drops after its last child.

## Gaps, named

Three of these were closed on 2026-12-19 — the canvas drop indicator, adding and styling
variants, and "New prop…"; see [`../m4b-gaps/`](../m4b-gaps/README.md). The list below is
kept as it was written.

- **No drop indicator on the canvas.** The layers tree lights the strip or row under the
  pointer; the canvas does not (a highlight there would light every ancestor too), so the
  canvas tells only through the drag tag and the result.
- **Variants:** their condition can be changed and a variant removed, but a new variant
  cannot be added nor its style edited yet; the inspector edits the base style only.
- **"New prop…" and a text fallback** (mockup 03) are not built: the schema is edited in the
  file. Unbinding a text keeps the last path segment as literal text.
- Drag-and-drop between tabs or onto the Rust component placeholders: not applicable until
  the launcher (M5).
