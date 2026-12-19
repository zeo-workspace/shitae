# Shitae (下絵) — a visual builder for GPUI (proposal)

Status: **decided; M0 to M5 built** (see [`ARCHITECTURE.md`](ARCHITECTURE.md)). Written 2026-12-18 from a read-only survey, revised the
same day with the operator's answers and a verification pass.

Shitae (下絵, "the underdrawing" — the sketch a painter lays down before the paint) is a
project of its own. This directory was named `yume/` until 2026-12-18; its earlier GPUI and
wgpu essays, spikes and upstream clones moved to [`ARCHIVED/`](../ARCHIVED/) the same day.

How it is built: [`ARCHITECTURE.md`](ARCHITECTURE.md). What it looks like:
[`mockups/`](mockups/).

## The problem

Every visual change in Zeo is drawn first in GPUI with static data, built as a debug
binary, captured on a private Xvfb display and approved from the screenshot
(`zeo-patches/scripts/xvfb-proof.sh`). Each iteration costs a Rust compile, so a
spacing tweak takes minutes and a round of five variants takes most of an hour.

## Decisions (operator, 2026-12-18)

| Question | Answer |
|---|---|
| Form | **A standalone application** — not a Zeo panel, not a development-only tool |
| Ambition | **Up to option D**: a drag-and-drop designer that generates GPUI Rust |
| Repository | **A hub directory for now** (`shitae/`); its own repository once code works |
| Licence (follows from the form) | The app is Apache-2.0 and links only GPUI; Zed's GPL `ui`/`theme` go in a separate, optional kit; `inspector_ui` is not reused |

## What exists (surveyed and verified 2026-12-18)

**Corrected 2026-12-19:** this section first said that no tool lets you drag elements and get
GPUI Rust back. Tailor, GPUI Forge and GPUI Studio do; see [`PRIOR-ART.md`](PRIOR-ART.md),
which also covers Qt, GTK and other toolkits. The pieces surveyed on 2026-12-18:

| Tool | What it does | Limits | Licence |
|---|---|---|---|
| **GPUI hot reload** (feature `hot-reload`, `crates/gpui/src/hot_reload.rs`, Zed `670a779a`, 2026-10-17) | Subsecond hot patching of a GPUI app run under `dx serve --hot-patch` | Debug builds only; needs `dx` at the pinned `=0.7.10`; struct layout or signature changes need a restart | Apache-2.0 |
| Zed inspector (`dev::ToggleInspector`; feature `inspector`) | Pick an element, see its layout, edit a `Div`'s style live, jump to the source line | In-process only, no tree export; one selected element; **nothing written back** | gpui part Apache-2.0, `inspector_ui` GPL-3.0-or-later |
| Zed component preview (crates `component`, `component_preview`) | A gallery of types deriving `RegisterComponent` | Zeo's own cards are almost absent | GPL-3.0-or-later |
| `longbridge/gpui-kit` (crate `gpui-component` 1.0.0, 2026-12-14, on gpui 0.3.0) | Component library and a `story` gallery | No designer | Apache-2.0 |
| `joris-gallot/gpui-devtools` 0.8.0 | Independent inspector with temporary style edits, on gpui 0.3 | Nothing written back | MIT |
| `gpui-rsx` 0.15.0, `gpui-markup` 0.5.4 | JSX-like macros expanding to GPUI calls | No reload gain | MIT |
| `crepuscularity` 0.5.0 | Templates rendered at runtime on GPUI | Self-described unstable | ISC |
| `Graham-04/gpui-hot-reload` | Patches on top of GPUI's hot reload (per-element hot functions, a patch budget) | Two commits on 2026-11-27, a fork of Subsecond | Apache-2.0 (file) |
| `cradiy/rovar` (v0.5.0, 2026-11-27) | A Figma-like editor in GPUI, its own binary `.rovar` format | Exports PNG/SVG only; GPUI export still "planned" | MIT |

GPUI itself is on crates.io (`gpui` 0.3.0, 2026-12-09, Apache-2.0) and has had its own
repository since that day, so a standalone application can depend on it without the Zed
workspace.

Prior art for "a designer over a document that generates code": **Slint** (a `.slint` DSL;
its design mode turns drags into text edits on the DSL; Rust generated or interpreted),
**Qt Designer** (`.ui` XML, one-way `uic`, user code wraps the generated class),
**Makepad** (a live DSL for layout and style, Rust for logic). All three keep a declarative
file as the source of truth and never parse code back — Shitae does the same.

## Options, revisited

| | What | Effort | Status after the survey |
|---|---|---|---|
| A | Static-data previews of every state | — | Folded into Shitae: the States gallery renders fixtures (mockup 02) |
| B | Hot reload for a preview binary | 1 day | **Upstream already, proven on Linux 2026-12-18**: a `render` edit drew in ≈ 1 s ([`spikes/M0-HOT-RELOAD.md`](spikes/M0-HOT-RELOAD.md)) |
| C | Edit style visually, written back to Rust | — | Superseded: Shitae writes a document and *generates* Rust, never edits it |
| D | A drag-and-drop designer generating GPUI Rust | 3–4 months to a first Zeo card | **Chosen** — see [`ARCHITECTURE.md`](ARCHITECTURE.md) |

## Not verified

- Whether `Graham-04`'s patches still apply to `zed-industries/gpui`. (That `dx` 0.7.10 patches
  a component in a second workspace crate was settled by
  [`spikes/M5-CROSS-CRATE.md`](spikes/M5-CROSS-CRATE.md).)
- The local Zed clone (`shitae/ARCHIVED/zed`, `4df7abd4`, 2026-11-14) is behind both upstream Zed
  and the GPUI repository; licences and the hot-reload source were read there.
- Qt Designer's licence terms (its custom widgets are covered in [`PRIOR-ART.md`](PRIOR-ART.md)).

Key sources, read 2026-12-18: https://zed.dev/blog/gpui-own-repository · https://crates.io/crates/gpui ·
https://github.com/Graham-04/gpui-hot-reload · https://github.com/cradiy/rovar ·
https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/subsecond/subsecond/src/lib.rs ·
https://docs.slint.dev/latest/docs/slint/guide/tooling/live-preview/
