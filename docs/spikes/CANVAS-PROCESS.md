# The canvas in its own process: result

Run 2026-12-19 on this host (Gentoo, x86_64, NVIDIA driver), three times, with no display, by
[`spike-canvas-process/`](../../spike-canvas-process/). Evidence: its `evidence/` (`run-1..3.jsonl`,
`frame.png`).

**Question.** Cambalache draws its canvas in a second process, so a widget that crashes does
not take the editor down. Could Shitae, at a usable speed?

**Method.** A child process draws `question_card.shitae` off screen with GPUI and writes the
pixels to a pipe. The parent asks for 200 frames, cycling the six fixtures, then makes the
child abort and starts another.

**Verdict: the drawing and the recovery work; the editor side is not built.**

| Measured (1520 × 1600 frame) | Three runs |
|---|---|
| Request to pixels in the parent, median | 9.3–9.6 ms |
| The same, p95 | 11.3–13.2 ms |
| Child aborts | noticed; the parent keeps running |
| First frame of the new child | 259–268 ms, identical picture |
| First frame ever, cold | 766 ms in run 1 |

About 10 ms fits a 60 Hz frame (16.7 ms), before the cost of showing the pixels.

## Not covered

- Showing the frames inside the editor's window.
- Mouse, selection and drop marks: the editor needs each node's position from the child.
- Rust components and hot patching in the child.
- `HeadlessAppContext` sits behind GPUI's `test-support` feature: no promise it stays.

## Decision it supports

Not needed for M6: [`M6-ZED-GPUI.md`](M6-ZED-GPUI.md) removed that blocker within one process.
What is left is crash isolation, and it is a real gap: nothing in Shitae catches a panic in a
Rust component, so one ends the editor. Since the same day the unsaved edits survive it
([`../proofs/recovery/`](../proofs/recovery/README.md)), which covers most of the loss for far
less work.
