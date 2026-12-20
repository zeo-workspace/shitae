# Shitae (下絵) — documentation

Shitae is a standalone visual designer for GPUI: it edits a document, renders it live, and
generates GPUI Rust from it. Read in this order:

| Document | What it answers |
|---|---|
| [`PROPOSAL.md`](PROPOSAL.md) | Why Shitae exists, what already exists elsewhere, and the operator's decisions |
| [`PRIOR-ART.md`](PRIOR-ART.md) | Similar builders (GPUI, Qt, GTK, .NET, mobile, web…), and what Shitae should take or avoid |
| [`TOOLKITS.md`](TOOLKITS.md) | Shitae, GPUI, Qt, Slint and the others side by side: features, what Shitae can do today, its limits |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | How it is built: the document model, rendering, code generation, kits and licences, milestones M0–M6, risks |
| [`AGENT.md`](AGENT.md) | How an AI agent would draw in Shitae through MCP — proposed, not built |
| [`mockups/`](mockups/) | What it looks like: `01-design.png`, `02-states.png`, `03-bindings.png` (HTML sources beside them) — **all three approved by the operator 2026-12-18**. `04-simple-edit.png`, `05-simple-state.png`, `06-simple-link.png`: a simpler, one-screen editor in plain words (`simple.html#edit`, `#state`, `#link`) — proposed 2026-12-19, then `07-mode-simple.png` and `08-mode-advanced.png` (`modes.html#simple`, `#advanced`): the same idea in two modes over one file, after M3E Canvas and GPUI Kit Canvas — proposed 2026-12-19. Then the studio, at real size (1920 × 1080): `09-studio-simple.png`, `10-studio-advanced-look.png`, `11-studio-advanced-data.png`, `12-studio-agent.png` (`studio.html`) — whole screens linked to each other, every piece with its icon, a simple mode to build fast, an advanced mode for the details, and an AI agent drawing with the same pieces. **04 to 12 are not approved and not built** |
| [`spikes/`](spikes/) | Experiments that decided something, one file each: [`M0-HOT-RELOAD.md`](spikes/M0-HOT-RELOAD.md), [`M5-CROSS-CRATE.md`](spikes/M5-CROSS-CRATE.md), [`M6-ZED-GPUI.md`](spikes/M6-ZED-GPUI.md), [`CANVAS-PROCESS.md`](spikes/CANVAS-PROCESS.md) |
| [`proofs/`](proofs/) | Executed evidence that a milestone is done: [`m1-gallery/`](proofs/m1-gallery/README.md), [`m2-editor/`](proofs/m2-editor/README.md), [`m3-equivalence/`](proofs/m3-equivalence/README.md), [`m4-drag-bindings/`](proofs/m4-drag-bindings/README.md), [`m4b-gaps/`](proofs/m4b-gaps/README.md), [`m5-launch/`](proofs/m5-launch/README.md), [`m5b-arguments/`](proofs/m5b-arguments/README.md), [`recovery/`](proofs/recovery/README.md), [`typed-text/`](proofs/typed-text/README.md), [`shot/`](proofs/shot/README.md), [`details/`](proofs/details/README.md), [`start/`](proofs/start/README.md), [`m6-kit/`](proofs/m6-kit/README.md), [`m6-equivalence/`](proofs/m6-equivalence/README.md) |

## Run it

```bash
cargo run -p shitae                                    # the start screen
cargo run -p shitae -- examples/question_card.shitae   # the editor (ctrl+s saves the canonical form, comments kept)
cargo test --workspace                                 # every test
bash scripts/m1-proof.sh                               # the M1 proof, on a private Xvfb display
bash scripts/m2-proof.sh                               # the M2 proof: edit, save, undo, on a copy
bash scripts/m3-equivalence.sh                         # the M3 proof: interpreter vs generated, pixel for pixel
bash scripts/m4-proof.sh                               # the M4 proof: drags and bindings, on a copy
bash scripts/m4b-proof.sh                              # the M4 gaps: variants, props, the drop mark
bash scripts/m5-proof.sh                               # the M5 proof: a Rust component hot-patched in the canvas
bash scripts/m5b-proof.sh                              # a component's arguments, typed, in the Bindings panel
bash scripts/recovery-proof.sh                         # unsaved edits survive a crash
bash scripts/typed-text-proof.sh                       # plain words in a text field; margin, limits, scroll
bash scripts/start-proof.sh                            # the start screen, with a stand-in file dialog
(cd shot && cargo run -- ../examples/question_card.shitae --out /tmp/pictures)   # a PNG of every state, no display
bash scripts/shot-proof.sh                             # the pictures: repeatable, and what a window shows
bash scripts/details-proof.sh                          # the small styles, clicked in the inspector
ZED_TREE=<tree> bash kit-zed/build.sh                  # the editor with Zed's design system, on a Zed or Zeo tree
bash scripts/kit-zed-proof.sh                          # the M6 kit proof
bash scripts/kit-zed-equivalence.sh                    # Zeo's card vs the canvas vs the generated code, pixel for pixel
cargo run -p shitae-launch -- <crate-dir> <view.shitae>   # the editor with that crate's components, under dx
cargo run -p shitae-gen -- <view.shitae> --out <view.rs> [--components <crate-dir> | --kit zed] [--check]   # print the Rust
```

Elsewhere in `shitae/`:

- `crates/shitae-doc/` — the document model: nodes, style ops, typed expressions, fixtures, edit commands.
- `crates/shitae-render/` — draws a document with GPUI at runtime (the canvas).
- `crates/shitae-kit-gpui/` — what generated code needs with plain GPUI: the theme colors, `get`.
- `crates/shitae-gen/` — prints a document as GPUI Rust (props structs + one view function).
- `crates/shitae-equiv/` — the equivalence harness and its checked-in generated code.
- `crates/shitae/` — the app (also a library, for launchers): Design (layers, canvas, inspector, drag-and-drop), States, Bindings; undo/redo, save.
- `crates/shitae-component/` — the `#[shitae_component::component]` marker (no-op, no dependencies).
- `crates/shitae-launch/` — finds a crate's components, writes its launcher, runs it under `dx serve --hot-patch`.
- `shot/` — `shitae-shot`, a workspace of its own because it needs GPUI's `test-support`.
- `data/` — the desktop entry, the icon and the `.shitae` file type.
- `kit-zed/` — the editor with Zed's theme, fonts, icons and controls (GPL, its own workspace); `examples/context_usage.shitae`.
- `examples/` — `question_card.shitae` and its six fixtures; `message_list.shitae`, margins, limits and scrolling; `thread_list.shitae`, the small styles; `question-card-project/`, the same card with its option row as a Rust component (its own workspace).

- `spike-hot-reload/` — the M0 spike's code, its script and its evidence.
- `spike-cross-crate/` — the M5.1 spikes: hot patch across crates, by pointer and through `HotFn`, inside and outside the workspace.
- `spike-zed-gpui/` — Shitae built on a Zed tree's GPUI, drawing Zed's `ui` components (GPL, since it links them).
- `spike-canvas-process/` — the canvas drawn by a child process, timed, then crashed.
- `ARCHIVED/` — the GPUI and wgpu research that predates Shitae (named `yume/` until
  2026-12-18), with the upstream Zed and wgpu clones it measured (gitignored).

To re-render a mockup after editing its HTML, serve `mockups/` on localhost and screenshot it
at 1600 × 1000, or 1920 × 1080 for `studio.html` (browsers block `file://` pages from `playwright-cli`).
