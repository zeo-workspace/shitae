# M5.1 — hot patch across workspace crates: result

Run 2026-12-19 on this host (Gentoo, x86_64), on a private Xvfb display (`:87`), by
[`spike-cross-crate/run-spike.sh`](../../spike-cross-crate/run-spike.sh), with `dx` 0.7.10
under an allowlisted environment. Evidence: `spike-cross-crate/evidence-*/` (`dx.log`,
`timings.txt`, `before.png`, `after.png`).

M0 left one case untested, the one Shitae's project launcher depends on: a component that
lives in a **second crate** of the workspace, edited while the app runs.

**Verdict: it works, on one condition.** The caller must route the call through
Subsecond's jump table (`subsecond::HotFn::current(f).call(..)`). Through a plain function
pointer, the window redraws with the **old** code, and nothing reports it.

| Run | Shape | Edit in `widgets/src/lib.rs` → new text drawn | Process |
|---|---|---|---|
| 1 `evidence-1-view-in-tip/` | the view lives in the binary crate, calls `spike_widgets::option_row()` directly | **555 ms** (dx: "Hot-patching … took 334ms") | same pid, 0 rebuilds |
| 2 `evidence-2-direct/` | launcher-shaped: the view lives in `host` (a library that never changes) and calls a `fn() -> AnyElement` the binary registered | **never**: the patch applied, GPUI refreshed the window, the row redrew with the old label (`renders_after_patch_with_old_label=1`) | same pid |
| 2 `evidence-2-hot/` | same, the host calls `subsecond::HotFn::current(draw).call(())` | **498 ms** (dx: 297 ms) | same pid, 0 rebuilds |

| 3 `evidence-3-outside-workspace/` | as 2-hot, but `widgets` is a path dependency **outside** the workspace directory | **never**: dx saw no change (0 patches, 0 rebuilds) | same pid |
| 4 `evidence-4-symlinked-member/` | as 3, with `widgets` made a member through a symlink inside the workspace | **never**: the change event arrives under the symlink path, but dx's file index holds the real path (`No entry for file in filemap`, from `--verbose`) | same pid |

Why runs 3 and 4 fail, from dx 0.7.10's source: `serve/runner.rs` drops every changed `.rs`
file that is not under the workspace root ("Skipping file outside workspace dir"), and after
the first build it re-keys its file index from rustc's dep-info, which names the real path,
not the symlink.

Why run 2-direct fails: a patch holds new copies of the functions that changed, plus a table from each old
address to its new one. Only calls that look the table up get the new copy. GPUI looks it up
for every view render (`view.rs`: `HotFn::current(render_view_impl::<V>)`), so in run 1 the
view's render — monomorphised in the binary crate, which every patch relinks — was replaced
and called the new row. In run 2 the view's render lives in `host`, which no patch touches,
and a stored pointer is just an address.

## What this decides for M5

- **The component registry calls every component through `HotFn`.** `shitae-render` takes
  `subsecond = "=0.7.10"` behind its `hot-reload` feature. It is not a new crate in the
  graph: gpui's own `hot-reload` feature already pins it at that version.
- The launcher crate stays thin (register and run); the Shitae app ships as a library.
- **The launcher must be a member of the project's own workspace** (runs 3 and 4). Copying
  the project crate elsewhere is no way out either: Zed's crates inherit their dependencies
  from their workspace (`gpui.workspace = true`). `shitae launch` therefore writes the
  launcher inside the project's workspace directory and, when the workspace does not list
  it, stops and prints the one `members` line to add; it never edits the project's
  `Cargo.toml` itself.
- A silent stale redraw is the failure to test for: the M5 proof must read *what* was drawn
  after a patch, not only that a redraw happened.

## Learned on the way

- dx's first build of the three-crate workspace: 48 s cold for GPUI from a fresh target,
  15 s after. `target/` reaches 14 GB; disposable, gitignored.
- `sed -i` writes a temp file beside the source, which dx sees first
  ("Hot-patching: widgets/src/sedXXXX"); harmless, the patch carries the real change.
- `gitleaks` over `target/dx/` (where dx stores the environment it was started with): clean.

## Later, in M5 itself

The spikes never crashed: their script ran dx directly and killed it. The M5 proof first ran
dx as a child of `shitae-launch`, left orphaned dx servers behind, and the app crashed on 3 of
5 launches until `shitae-launch` exec'd dx ([`../proofs/m5-launch/`](../proofs/m5-launch/README.md)).
Runs 5 and 6 (`evidence-5-repeat-*`, `evidence-6-host-outside-*`: 8 runs, 0 crashes) are the
repeats made while ruling the code out.

## Not tested

- A change Subsecond cannot patch (a struct's fields, a signature).
- Many patches in one session.
- Wayland, a real GPU.
