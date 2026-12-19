# M5 — Rust components, linked and hot-patched: proof

Run 2026-12-19 by [`scripts/m5-proof.sh`](../../../scripts/m5-proof.sh) on a private Xvfb
display (`:89`), with `dx` 0.7.10 and an allowlisted environment, on
[`examples/question-card-project/`](../../../examples/question-card-project/). The project's
source file is restored on exit.

**Verdict: done.** `OptionRow` (`components/src/option_row.rs`) is drawn in Shitae's canvas
by its own Rust code. Editing that file while Shitae runs redraws the canvas in under a
second, in the same process, with no rebuild. Without a launcher the same document opens in
the plain `shitae` binary with the component drawn as a placeholder.

| Check | Result | Evidence |
|---|---|---|
| `shitae-launch` finds `#[shitae_component::component] option_row` and writes the launcher | `launcher_written … components: option_row` | `launch.log` |
| The editor starts with the component registered and draws it | `start … components: option_row`; the "Recommended" tag drawn by Rust | `before.png` |
| `RECOMMENDED_TAG` edited in the `.rs` → the new tag drawn | **444 ms** in this run; 429–807 ms over five runs in a row (dx's own patch: 300–550 ms) | `results.txt`, `after.png` |
| Same process, no rebuild | 1 hot patch, 1 build (the first), same pid before and after | `results.txt` |
| No render after the patch draws the old code | 0 | `results.txt` |
| Every fixture on the States tab draws the patched component | all six | `states-after.png` |
| The same document in the plain `shitae` binary (no launcher) | opens with 0 warnings; each row is the amber `option_row · Rust component` placeholder | `without-launcher.png` |

The renderer side is covered by tests: a component node's arguments are evaluated in its
scope and reach the registered function; its refusal is a drawing problem; an argument that
does not resolve is a check error (`crates/shitae-render/tests/components.rs`, Red probe: with
the registry skipped, 2 of 3 fail). The launcher side: signatures, module paths, duplicate
names, unsupported argument types, generated Rust that parses, and the refusal when the
project's workspace does not list the launcher (`crates/shitae-launch/tests/launch.rs`, Red
probe on the last: the check disabled, it fails).

Also run the same day, all green: `cargo test --workspace` (41 tests), `cargo clippy
--workspace --all-targets -D warnings` and with `-p shitae --features hot-reload`,
`cargo fmt --check` (here and in the example project), `shellcheck` + `shfmt` on every
script; `gitleaks` on `crates/`, `scripts/`, `docs/`, the example's components and the
environment dx captured (`target/dx/`): no leaks. That capture holds the allowlist plus dx's
own variables (34 names, none of them a credential).

## How it is shaped, and why

The two spikes in [`../../spikes/M5-CROSS-CRATE.md`](../../spikes/M5-CROSS-CRATE.md) decided it:

- The registry calls each component through `subsecond::HotFn`: through a plain pointer the
  canvas redraws with the **old** code and reports nothing.
- The launcher is a member of the project's own workspace: dx patches only files inside the
  workspace root. `shitae-launch` refuses, and prints the line to add, when the workspace does
  not list it; it never edits the project's `Cargo.toml`.
- `#[shitae_component::component]` is a no-op attribute from a dependency-free crate;
  `shitae-launch` reads the signature with `syn` and writes the adapter, so a project pays
  nothing for the marker.

Names differ from the plan in `ARCHITECTURE.md`: the attribute is
`#[shitae_component::component]` (a project should not depend on the editor to mark a
function) and the command is the `shitae-launch` binary (the scanner and its `syn` stay out of
the launcher's own build).

## Found by running it

- **SIGSEGV in the live app on 3 of 5 launches** — caused by this proof, not by Subsecond. The
  first version of `shitae-launch` ran dx as a child; the proof stopped `shitae-launch`, and
  dx lived on. Nine orphaned dx servers, from earlier runs, kept watching the project and
  writing patches into the same `target/dx/`, each against the address layout of an app that
  no longer existed. The core dumps showed it: two crashes in two processes with different
  ASLR bases jumped to the **same** absolute address, `0x556867c7baa0`, from the same offset in
  the patch library, whose stubs are `jmp *0(%rip)` followed by a baked-in absolute address.
  Fixed at the cause: `shitae-launch` now `exec`s dx, so stopping it stops dx. The proof
  refuses to start while a dx serves the project (tested with a fake one) and warns if one
  is left afterwards. Five runs in a row after the fix: five green, no dx left.
- The minimal spike never crashed (10 runs, plus 4 with its host crate outside the
  workspace), because its script ran dx directly and killed it — which is what pointed at
  the process tree rather than at the code.

## Gaps, named

- ~~**Component arguments are edited in the file.**~~ Closed 2026-12-19: the Bindings panel
  lists them, typed by the launcher ([`m5b-arguments/`](../m5b-arguments/README.md)).
- ~~**`shitae-gen` still refuses component nodes.**~~ Closed 2026-12-19: `--components
  <crate dir>` prints the call, pixel-equal to the interpreter
  ([`m3-equivalence/`](../m3-equivalence/README.md#extended-2026-12-19-a-rust-component)).
- **Argument types**: `SharedString`, `String`, `bool`, `i64` — the expression language's
  types. Handlers and lists are not passed.
- **One version of GPUI.** A component's element must be the editor's GPUI type: the example
  uses crates.io `gpui = "=0.3.0"`. Zeo builds against Zed's own tree, so M6 needs Shitae
  built against that GPUI (or a `[patch]`), not this one.
- Not exercised: a change Subsecond cannot patch (a struct's fields, a signature), many
  patches in one session, Wayland, a real GPU.
