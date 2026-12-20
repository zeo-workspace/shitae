# The small styles in the inspector: proof

Run 2026-12-20 by [`scripts/details-proof.sh`](../../../scripts/details-proof.sh) with the real
editor, on a private Xvfb display and a copy of the example. Raw output: `results.txt`.

| Checked | Picture |
|---|---|
| Nine clicks write nine styles and nothing else; nine undos give the file back byte for byte, nine redos the edit | `edited.png` |
| A second click takes an on/off style away | |
| "mouse over" writes to the layer's hover style and leaves the base alone | `hover.png` |
| A layer placed over a corner stays there when selected | `selected.png`, `unselected.png` |

That the generated Rust draws the same is the pixel test's job: the `threads` lines of
[`../m3-equivalence/results.txt`](../m3-equivalence/results.txt) for plain GPUI, and `fits`, `cut` and
`done` in [`../m6-equivalence/results.txt`](../m6-equivalence/results.txt) for Zed's controls.

**Not covered:** the four distances of an absolute layer and the width share by click (same control
as the height share and the spacing steppers), and Wayland.
