# M3 — the generator and the pixel equivalence test: proof

Run 2026-12-18 by [`scripts/m3-equivalence.sh`](../../../scripts/m3-equivalence.sh) on a
private Xvfb display (`:90`), the harness started with an allowlisted environment.

**Verdict: done.** `shitae-gen` prints `examples/question_card.shitae` as GPUI Rust that
compiles with no warning under the workspace's clippy rules, and that Rust draws every
fixture exactly as the interpreter does.

| Check | Result | Evidence |
|---|---|---|
| The generated code compiles | `crates/shitae-equiv` builds it as part of the workspace (`cargo clippy --workspace --all-targets`: clean) | [`generated/question_card.rs`](../../../crates/shitae-equiv/src/generated/question_card.rs) |
| It is what the document generates today | `shitae-gen --check` at the start of the script, and a test in `cargo test` | `gen_fresh` in the script's output |
| It draws like the interpreter | all six fixtures: **0 differing pixels** between the two cells | `results.txt`, one PNG per fixture (interpreter left, generated right) |
| The pass is not vacuous | each cell holds 1793–3162 colors (a drawing, not a blank); two different fixtures do differ (control) | `results.txt` |
| A drift between the two is caught (Red) | `Rounded(Md)` changed to `rounded_lg` in the interpreter only: five fixtures DIFFERENT, exit 1. `answered` stays equal, and should: no node with that radius is drawn in that state | `red-probe.txt` |

Also run the same day, all green:

- `cargo test --workspace` — 21 tests; the four new ones: the checked-in harness code is
  fresh; the same document prints the same bytes; an index prints through `get` with a
  fallback and the output has no `unwrap()`/`expect(`; a Rust component, an unknown theme
  token, a keyword as a name, `when` on the root and an invalid binding are refused.
- `cargo clippy --workspace --all-targets`, `cargo fmt --check`, `shellcheck` + `shfmt`.
- `gitleaks dir` on `crates/`, `scripts/`, this directory: no leaks. No external
  dependency added: `Cargo.lock` gains only the three new workspace crates.

## How the test works

`crates/shitae-equiv` opens one 1000×700 window per fixture and draws the fixture twice,
in two 460 px cells at whole-pixel offsets: left through `shitae-render` (the canvas), right
through the generated `question_card()` with props built by the generated fixture adapter.
The script crops inside the two cells and compares them with ImageMagick (`compare -metric
AE`). The crop stays inside the cells because, with no window manager, GPUI draws its own
window edge, and that edge differs between the halves (a 1 px column, measured on the first
run) without being part of the design.

## Choices worth knowing

- **No `prettyplease`.** The architecture named it; the generator prints its own layout
  instead (one call per line, short elements inline), because the output is a restricted
  shape and that avoided three new dependencies. The file is excluded from `cargo fmt`
  (`#[rustfmt::skip]` on the module), so formatting cannot make it stale.
- **One color table.** `shitae-kit-gpui` holds every theme token once; the interpreter
  looks tokens up by name, generated code reads `colors.surface`. Same values on both
  paths by construction.
- **A failed index cannot panic in generated code.** The interpreter draws a red problem
  box; generated code falls back (false, empty text, no items). The two differ only on
  data the designer already flags, and no fixture of the example hits it.
- **Not generated:** `when`/`repeat` on the root. (Rust components: since 2026-12-19,
  below.) Handler props are emitted as
  `Option<ClickHandler>` fields but bound to nothing until M4.
- The equivalence test covers two documents. Each new op or kind needs a fixture that draws
  it before it counts as covered.

## Extended 2026-12-19: a Rust component

The same script now runs a second suite on `examples/question-card-project/`, whose option
rows are the Rust component `option_row` (M5). The left cell calls it through a
`ComponentRegistry`, as a launcher does; the right cell runs the code `shitae-gen
--components examples/question-card-project/components` printed:
`question_card_components::option_row::option_row(o.label.clone(), o.recommended, i == props.selected)`.

| Check | Result | Evidence |
|---|---|---|
| Fresh | `gen_fresh` for both generated modules at the start; a test in `cargo test` | `results.txt` |
| Equal | all six fixtures `component …`: **0 differing pixels**; the control sees 464 | `results.txt`, `component-*.png` |
| Not vacuous | `option_row` logged 16 renders during the suite (it logs only for a recommended row), so the component ran; an interpreter cell without it draws a dashed placeholder, which cannot compare equal to the generated call. `component-default.png` is pixel-identical to `default.png`: the Rust row draws what the document's row drew | `harness.log` |
| Red | `recommended` and `selected` swapped in the generated call (both `bool`, so it compiles): `single option` **106 differing pixels**. The other five fixtures select the recommended option, so they cannot see that swap — a fixture with a selection off the recommendation would | run by hand, file restored, `--check` fresh after |

`cargo test --workspace`: 46 tests; the four new ones in `crates/shitae-gen/tests/components.rs`:
the checked-in module is fresh; the call follows the signature, not the document's map order
(Red: with the order reversed, three of the four fail); arguments convert to the function's
types (`SharedString::from` for a literal, `.to_string()` for `String`, a fallible index
falls back to the default); a call that would not compile is refused — an argument unset,
extra, of the wrong type, an unknown component, no `--components`. `examples/` joined the
workspace's `exclude` so the harness can depend on the example's components crate.
