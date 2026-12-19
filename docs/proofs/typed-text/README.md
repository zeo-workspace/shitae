# Plain words in a text field, margins, limits and scrolling: proof

Run 2026-12-19 by [`scripts/typed-text-proof.sh`](../../../scripts/typed-text-proof.sh) in the real
editor, on a private Xvfb display and on copies of the examples. Raw output: `results.txt`.

| Check | Result | Evidence |
|---|---|---|
| `bind` on a fixed text | keeps the word as a quoted expression; before, the edit was refused | `bound.png` |
| Words typed without quotes in a bound field | become fixed text; before: "unknown name `Skip`" | `words.png`, no `edit_refused` in the log |
| Selecting a list, then scrolling it | the outline stays on the visible part | `outline.png`, `outline-scrolled.png` |
| Margin, Max height and Scroll in the inspector | each writes exactly one more op | `limits.png` |

The generated code draws the same as the canvas, at rest and after the wheel: the `messages` lines
of [`../m3-equivalence/results.txt`](../m3-equivalence/results.txt).

A wrong path such as `props.titel` is still refused with the reason: only words that are not an
attempt at an expression become text (`crates/shitae-doc/tests/typed_text.rs`).

Not covered: the Zed kit's own proofs (`kit-zed-*.sh`) need a Zed tree built and were not rerun;
its checked-in generated code is unchanged by this work.
