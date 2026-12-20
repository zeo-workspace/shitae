# Shitae (下絵) — architecture

Status: **M0 to M5 built; M6 started (the Zed kit).** Written 2026-12-18 after the operator's decisions in
[`PROPOSAL.md`](PROPOSAL.md): a standalone application, aimed
at option D (a drag-and-drop designer that generates GPUI Rust), living in the hub for now.
Mockups: [`mockups/`](mockups/) (`01-design.png`, `02-states.png`, `03-bindings.png`), all three
approved by the operator on 2026-12-18.

## Base decisions (operator, 2026-12-18)

| | Decided |
|---|---|
| Document format | **RON** (serde), comments allowed, byte-stable printing |
| Dragging | **Reorders or reparents in the flex tree**; free x/y only for `absolute()` nodes |
| Bindings | **A minimal, type-checked expression language**; anything more is a Rust component |
| Licence | **The app is Apache-2.0 on GPUI alone**; Zed's GPL `ui`/`theme` live in an optional `shitae-kit-zed` |

## The one decision everything else follows from

**The designer edits a document, never Rust.** A GPUI view is Rust rebuilt every frame,
with closures and entity state; there is no retained tree to read back, and one source line
can draw many elements. Every tool that made a round trip work (Slint, Qt Designer, Makepad)
did it the same way: a declarative file is the source of truth, Rust is *generated* from it
one way, and hand-written code wraps the output instead of being edited by the tool.

So Shitae owns two artefacts per view and touches nothing else:

| File | Who writes it | Edited by hand? |
|---|---|---|
| `designs/<view>.shitae` | Shitae (text, diffable, reviewed in git) | allowed, but rare |
| `src/generated/<view>.rs` | `shitae gen` | **never** — header `@generated`, regenerated on save |
| `fixtures/<view>.ron` | the operator, in Shitae or an editor | yes |
| everything else in the crate | the developer | yes — Shitae never writes it |

The developer's own code fills a generated `<View>Props` struct and calls the generated
`fn <view>(props, cx) -> impl IntoElement`. Logic, entities, actions and async stay in Rust.

## Parts

```
             ┌───────────── shitae (the app, Apache-2.0) ──────────────┐
 .shitae ──► │ shitae-doc ──► shitae-render ──► canvas / States gallery │
 fixtures ─► │     │  ▲                                                │
             │     │  └── edits (inspector, tree, drag-and-drop, undo)  │
             │     └────► shitae-gen ──► src/generated/<view>.rs        │
             └──────────────────────────────────────────────────────────┘
                     kits: shitae-kit-gpui (Apache) · shitae-kit-zed (GPL, optional)
 project launcher (per crate, optional) = shitae app + the crate's Rust components,
 run under `dx serve --hot-patch` so those components patch in about a second
```

### `shitae-doc` — the document model

A tree of nodes, serialised as RON (Rust-native, comments allowed, serde round-trips it
byte-stably with a fixed field order). Each node:

- `id` — stable, generated once (a short ULID). Survives reorder and rename, so a diff of a
  `.shitae` file shows what moved, and undo, selection and fixtures key on it.
- `name` — the layer name the operator sees (`options`), also the Rust identifier where one
  is needed.
- `kind` — `Div` (with `h_flex`/`v_flex` as presets), a kit primitive (`Label`, `Button`,
  `Icon`, `Divider`…), `Component(path)` for a hand-written Rust component, or `Slot` (a
  child the caller supplies).
- `style` — an ordered list of **style ops**, each a typed value that maps to exactly one
  GPUI `Styled` call: `Gap(S1)`, `Px(S2)`, `Py(S1p5)`, `Bg(Theme("surface_background"))`,
  `Rounded(Md)`, `Border(1)`… Spacing and radius use GPUI's scale names (`gap_1`, `p_1p5`),
  not pixels, so generated code reads like code a person writes. Two ops read data, for drawing
  that is a chart more than a layout: `W(Share(expr))`, a width in ten-thousandths of the
  parent's, and `Bg(Palette(expr))`, the theme's nth accent color.
  `Mono` is the one op each side resolves by itself: the theme's monospaced font.
- `hover` — style ops that apply under the pointer. The node gets an element id, because GPUI
  keeps hover state by id; the root cannot have one, since its caller owns it.
- `bind` — property ← expression, e.g. `text ← props.title`.
- `repeat` — `for <item> in <expr>` (renders the subtree once per element).
- `when` — a condition; the subtree renders only if it holds.
- `children`.

**The expression language is deliberately tiny:** paths into `props` (`props.options`),
`.clone()`, indexing, comparison, `!`, literals. It type-checks against the props schema,
which is what lets the inspector offer only valid bindings (mockup 03). Anything more is code
and belongs in a Rust component. This is the line that keeps the document a document.

The **props schema** lives in the same file: field names and types (`SharedString`,
`Vec<QuestionOption>`, `usize`, `ClickHandler`). `shitae gen` emits the struct.

### The style-op table — one source, two consumers

Every style op is declared once, in a table that drives both rendering paths:

- `shitae-render` (interpreter) dispatches the op to the GPUI method at runtime;
- `shitae-gen` prints the same method name into Rust.

A single table is what keeps the canvas and the compiled code from drifting. The table is
also the **GPUI compatibility surface**: when GPUI renames or adds a `Styled` method, it
changes in one place. Shitae pins one GPUI version (crates.io `gpui = "=0.3.x"` today), the
same way Zeo pins one Zed commit.

### `shitae-render` — the canvas without a compile

Walks the document with a fixture's values and builds GPUI elements at runtime. Edits redraw
in a frame because nothing is compiled — this is the speed gain over today's loop (edit Rust,
build, Xvfb, screenshot). The same renderer draws the States gallery: one card per fixture
(mockup 02), which replaces option A's "register every card in the component preview".

**Selection and measurement** do not need GPUI's inspector. The renderer knows which node
produced which element, so it records each node's bounds after layout and draws the
blue-pencil overlay (selection, padding, gap, distances) on top. A node inside a `repeat`
is one node with N instances; selecting any instance selects the node, and the overlay
says how many it repeats (mockup 01).

### `shitae-gen` — Rust out, one way

Prints a module per view: the props struct, and one `fn` returning a `Div` as a fluent
method chain, one call per line (its own printer; `prettyplease` was the plan, dropped in
M3 to avoid three dependencies), with an `@generated` header. Never parsed
back. Deterministic: the same document always prints the same bytes, so `shitae gen --check`
can run in CI and pre-commit to catch a hand edit or a stale file. A component node prints as
a call into the crate that defines it (`--components <crate dir>`), its signature read by the
same scanner as the launcher's, so the two cannot disagree on argument order or types.

**The equivalence test** is what makes two rendering paths safe: for every fixture, draw the
view through the interpreter and through the compiled generated code, headless, and compare
the pixels. A mismatch is a bug in the op table, caught before it reaches a designer.

### Edits

All edits — inspector fields, the layers tree, drag-and-drop, insert from the library — are
commands on the document (`SetStyle`, `Move`, `Insert`, `Bind`, `Wrap`…), which gives undo
and redo for free and keeps saving a matter of printing the tree.

**Drag-and-drop works with flex, not against it.** GPUI lays out with flexbox (Taffy), so a
drag is a *reparent or reorder*: the drop indicator shows the gap between siblings or the
container that would receive the node. Absolute positioning exists only for nodes that are
`absolute()` in GPUI too. A designer that let you place things at x/y would generate code
nobody would keep.

**Tracing an existing view — the literal 下絵.** Zeo's current cards are Rust, and Rust
cannot be imported. Instead a screenshot (from `xvfb-proof.sh`) goes *under* the canvas at
low opacity, and the view is redrawn over it, then the hand-written `render` is replaced by a
call to the generated function. That is a one-time port per view, chosen by the operator,
never automatic.

### Kits — what the library offers, and the licence line

| Crate | Offers | Licence |
|---|---|---|
| `shitae-kit-gpui` | GPUI's own elements (`div`, text, `svg`, `img`) and `h_flex`/`v_flex` presets | Apache-2.0 |
| `shitae-kit-zed` | Zed's `ui` crate (`Label`, `Button`, `Icon`, …) and the `theme` color tokens | **GPL-3.0-or-later** |
| `shitae-kit-gpui-component` (later) | `longbridge/gpui-kit`'s components | Apache-2.0 |

Verified 2026-12-18 in `shitae/ARCHIVED/zed` (`4df7abd4`): `gpui`, `gpui_macros`, `refineable`,
`util`, `collections` are Apache-2.0; `ui`, `theme`, `component`, `inspector_ui` are
GPL-3.0-or-later. So **the Shitae app is Apache-2.0 and links only GPUI**; the Zed kit is a
separate crate, loaded only by a project launcher of a GPL project such as Zeo. The mockups
show the Zed kit because Zeo is the first user. Shitae never reuses `inspector_ui`.

### Rust components and hot reload (the project launcher)

Some parts of a view are code, not layout: `OptionRow` with its own state and handlers. Those
stay Rust, marked `#[shitae_component::component]` (a no-op attribute from a crate with no
dependencies), whose arguments Shitae fills from expressions evaluated in the node's scope.
Shitae places them, sizes them, binds their props — and draws them as opaque boxes
(mockup 03, dashed amber).

To draw *real* components, Shitae must link them. A standalone binary cannot link an
arbitrary crate, so `shitae-launch` writes a tiny launcher crate per project (the Shitae app
as a library + the project's crate, one adapter per component) **inside the project's
workspace**, which must list it — dx patches only files under the workspace root — and
replaces itself with `dx serve --hot-patch` on it. The registry calls every component
through `subsecond::HotFn`; through a plain pointer a patch would redraw the old code
([`spikes/M5-CROSS-CRATE.md`](spikes/M5-CROSS-CRATE.md)). GPUI already supports this upstream: feature `hot-reload`
(`crates/gpui/src/hot_reload.rs`, Zed `670a779a`, 2026-10-17), Subsecond pinned at `=0.7.10`,
debug builds only. A change to a component's body patches in about a second; a change to a
struct's layout or a signature needs a rebuild — Subsecond's own limit, surfaced in the log
pane rather than hidden.

Without a launcher, Shitae still works on documents alone: Rust components draw as
placeholders sized by their fixture.

## Milestones

Each ends on executed evidence, never on "it should work".

| | Delivers | Done when | Estimate |
|---|---|---|---|
| M0 | Spike: upstream GPUI hot reload on Linux | **done 2026-12-18** — a `render` edit drew in ≈ 1 s, no restart, GPUI 0.3.0 from crates.io ([`spikes/M0-HOT-RELOAD.md`](spikes/M0-HOT-RELOAD.md)) | 1 day |
| M1 | `shitae-doc` + `shitae-render` + fixtures; canvas and States gallery, read-only | **done 2026-12-18** — `examples/question_card.shitae` draws all six states of mockup 02; a save is on screen in 0.1–0.2 s; a broken save keeps the last good document ([`proofs/m1-gallery/`](proofs/m1-gallery/README.md)) | 1 day |
| M2 | Inspector, layers tree, commands, undo, save | **done 2026-12-18** — gap, background and name edited through the window change exactly those fields; undo/redo + save give the earlier files back byte for byte; margin, Stretch, variant/`when` editing and drag are named gaps, moved to M3/M4 ([`proofs/m2-editor/`](proofs/m2-editor/README.md)) | 1 day |
| M3 | `shitae-gen` + the pixel equivalence test | **done 2026-12-18** — the example's generated code compiles clean and draws all six fixtures with 0 differing pixels against the interpreter; a deliberate drift in the op table fails it; printed without `prettyplease` (no new dependency) ([`proofs/m3-equivalence/`](proofs/m3-equivalence/README.md)) | 1 day |
| M4 | Drag-and-drop, insert, bindings, `repeat`, `when` | **done 2026-12-18** — drops from the layers tree, the palette and the canvas reorder and reparent (a text node never takes children); the Bindings tab binds text and conditions from type-checked options only; the edited document still generates Rust; adding variants, "New prop…" and a canvas drop indicator, named as gaps, were closed 2026-12-19 (variants added and styled in the inspector, props added/renamed/removed with the fixtures following, a drop mark on the canvas); the text fallback is still open ([`proofs/m4-drag-bindings/`](proofs/m4-drag-bindings/README.md), [`proofs/m4b-gaps/`](proofs/m4b-gaps/README.md)) | 1 day |
| M5 | `shitae-launch` + `#[shitae_component::component]` + hot patching | **done 2026-12-19** — `option_row` edited in its `.rs` redraws in the canvas in 429–807 ms (five runs), same process, no rebuild, in every fixture; the plain editor draws it as a placeholder. A dx left running by an earlier launch crashed the app (SIGSEGV, 3 of 5) until `shitae-launch` exec'd dx. One GPUI shared with Zeo, the gap left here, was proven possible the same day ([`spikes/M6-ZED-GPUI.md`](spikes/M6-ZED-GPUI.md)) ([`proofs/m5-launch/`](proofs/m5-launch/README.md)); the other two closed the same day: component arguments in the Bindings panel, typed by the launcher ([`proofs/m5b-arguments/`](proofs/m5b-arguments/README.md)), and `shitae-gen` printing component calls, pixel-equal to the interpreter in all six fixtures ([`proofs/m3-equivalence/`](proofs/m3-equivalence/README.md)) | 1 day |
| M6 | `shitae-kit-zed` + one Zeo card ported end to end (traced) | the ported card ships in a Zeo patch and its Xvfb proof matches the old one. Blocker cleared 2026-12-19: Zed's `ui` components draw in the canvas ([`spikes/M6-ZED-GPUI.md`](spikes/M6-ZED-GPUI.md)). **Kit done the same day** (`shitae::run_with`, theme, fonts, icons, four controls; [`proofs/m6-kit/`](proofs/m6-kit/README.md)). **Generated code done the same day**: `shitae-gen --kit zed`, the Context Usage card at 0 pixels from Zeo's own in every state ([`proofs/m6-equivalence/`](proofs/m6-equivalence/README.md)). **The patch is written and proven**: Zeo with and without it, 0 pixels apart (zeo-patches `0460`, branch `shitae/context-usage-view`; hub `docs/assets/zeo-0460-context-card-generated-2026-12-19`). Left: shipping it in a Zeo release | 1–2 weeks |

Roughly three to four months to M6 when planned; M0 to M5 took two days. What M0 left
untested — a component in a second workspace crate — was M5's first check, and it shaped the
launcher (`HotFn` calls, a member of the project's workspace).

## Risks

- **GPUI churn.** GPUI moved to its own repository on 2026-12-09 and is on crates.io
  (0.3.0); Zeo pins a Zed commit. The op table is where a churn hits, and the equivalence
  test is where it shows.
- **Two renderers drifting.** Contained by the single op table and the pixel test (M3);
  without both, the canvas would lie.
- **`dx` as a dependency.** Hot reload needs dioxus-cli at the exact version GPUI pins.
  Subsecond also cannot change struct layouts, and resets thread-locals in a patched crate.
  The document path (M1–M4) does not need it at all. And `dx` saves its full environment
  in plain text under `target/dx/.captured-args/` (found in M0, with API keys in it), so
  `shitae-launch` starts it with an allowlisted environment, never the caller's. A dx that
  outlives its launch keeps patching the shared `target/dx/` against a dead app's addresses
  and crashes the next one (M5), so `shitae-launch` execs dx rather than spawning it.
- **One GPUI per process.** A component's element must be the editor's GPUI type. Shitae
  uses crates.io `gpui =0.3.0`; Zeo builds the copy in its own tree. **Solved for M6
  2026-12-19**: `[patch.crates-io]` builds Shitae, unchanged, on the tree's copy
  ([`spikes/M6-ZED-GPUI.md`](spikes/M6-ZED-GPUI.md)). It holds while both call themselves 0.3.0.
- **A component that panics ends the editor.** Nothing catches it. Every edit is kept outside
  the project before it is drawn and offered at the next start
  ([`proofs/recovery/`](proofs/recovery/README.md)).
- **The expression language growing.** Each request to bind "just a little logic" pushes the
  document toward being a programming language. The answer stays: write a Rust component.
- **Kit coverage.** A Zed `ui` component the kit does not describe can only be a Rust
  component. Start with the ones Zeo's cards use.
