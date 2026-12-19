# M4 gaps — variants, props, the canvas drop mark: proof

Run 2026-12-19 by [`scripts/m4b-proof.sh`](../../../scripts/m4b-proof.sh) on a private
Xvfb display (`:89`), driven by `xdotool`, the app started with an allowlisted environment,
on a temp copy of the example and its fixtures.

**Verdict: three of the four gaps [M4 named](../m4-drag-bindings/README.md#gaps-named) are
closed.** A variant can be added and its style edited in the inspector; a prop can be added,
renamed and removed from the Props panel, and the fixtures follow; the canvas marks the node
a drop would land on, and the mark goes away on release even when nothing takes the drop.
The text fallback of mockup 03 is still not built.

| Check (read back from the saved files) | Result | Evidence |
|---|---|---|
| Design: title selected, "+ variant", Background › | a second variant, `when: "props.options[props.selected].recommended"` (the first condition that type-checks), with `Bg(Theme("background"))`; the old variant untouched | `variant.png`, `edits.diff` |
| Bindings: "+ text", rename `prop_1` to `subtitle`, bind the title to it | `(name: "subtitle", ty: Text)` declared, the title reads `props.subtitle` | `props.png`, `edits.diff` |
| The fixtures follow the props edit | each of the 6 fixtures gained `"subtitle": ""`; no fixture warning on screen | `edits.diff` |
| Canvas drag of the kicker over the footer, then off the card, released on empty canvas | `#6B9BF2` (the drop mark) pixels in the footer band: 0 before, 423 during, 0 after; no `drop` logged | `before-drag.png`, `during-drag.png`, `after-release.png` |
| The edited document still generates Rust | `shitae-gen` exit 0 | `results.txt` |
| Undo ×5 + save | document **and fixtures file** back byte for byte, the fixtures' comment included | `results.txt` |

Also run the same day, all green:

- `cargo test --workspace` — 30 tests; new: a variant gets its own style; props are added,
  renamed and removed only when safe (a used prop cannot be renamed or removed); fixtures
  follow add, rename and remove (Red probe: with the following disabled, every fixture
  reports `missing prop` and the test fails).
- `cargo clippy --workspace --all-targets -D warnings`, `cargo fmt --check`,
  `shellcheck` + `shfmt` on every script.
- The M2, M3 and M4 proofs, rerun: green. M2's inspector clicks moved down 115 px (the new
  "Style of" section); its results are unchanged, its screenshots regenerated.
- `gitleaks` on `crates/`, `scripts/`, `docs/`, `examples/`: no leaks. No dependency added.

## Found by running it

- **Adding a prop made every fixture complain.** The first run showed six
  `missing prop prop_1` banners above the canvas: the document accepted the edit, but the
  fixtures still lacked the value. Props edits now carry into the fixtures (an empty value on
  add, the key moved on rename, dropped on remove), undo and redo step both together, and a
  save writes the fixtures file only when an edit changed it.
- **A rewritten fixtures file loses its hand layout.** The first save after a props edit
  prints the fixtures canonically: keys sorted, one item per line, the leading comment gone.
  When undo brings the fixtures back to what was read, the save writes the original text
  again, so a round trip costs nothing.
- **The mark is invisible on a tiny target.** Dropping onto a radio dot marks a 10 px box the
  drag tag nearly covers; the larger the target, the clearer the mark.

## Gaps, named

- **Text fallback** (mockup 03: what a bound text shows when the value is empty) is not
  built. Unbinding a text still keeps the last path segment as literal text.
- **A long variant condition overflows the inspector's "Style of" button** instead of
  being cut with an ellipsis.
- **Text fields only type and erase** — no selection, no cursor movement — so renaming
  means erasing first.
- **Comments in a fixtures file are lost** once a props edit rewrites it (above).
