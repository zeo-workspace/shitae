# M5 gaps — a component's arguments in the Bindings panel: proof

Run 2026-12-19 by [`scripts/m5b-proof.sh`](../../../scripts/m5b-proof.sh) on a private
Xvfb display (`:92`), driven by `xdotool`, the app started with an allowlisted environment,
on a temp copy of `examples/question-card-project/` whose launcher `shitae-launch` wrote for
the copy (a launcher bakes its document path in).

**Verdict: the first gap [M5 named](../m5-launch/README.md#gaps-named) is closed.** Selecting
a Rust component node in Bindings mode lists its arguments with their types, each with the
expression it reads now and only the expressions of that type in scope there; a pick rebinds
it, Unset removes it, undo walks both back.

| Check | Result | Evidence |
|---|---|---|
| Bindings, an option row selected (`qc-option`, the `option_row` component) | "Arguments of option_row": `label: text`, `recommended: bool`, `selected: bool`, from the signature the launcher registered; `o.label` offered for `label`, `i` (an int) not | `arguments.png` |
| `label` → `props.title` | every row draws the title, in the Rust component | `label-bound.png` |
| `recommended` → Unset | "not set" in the panel; each row draws the problem box, the reason shown **once** for the three items of the repeat | `recommended-unset.png` |
| Saved B (read back from the file, layout-blind) | `Component(name: "option_row", props: {"label": "props.title", "selected": "i == props.selected"})` | `results.txt`, `edits.diff` |
| Undo ×2 + save | the document back byte for byte | `results.txt` |
| The same document in plain `shitae` (no launcher, so no signature) | the arguments the document sets, each with Unset only, and why: "No launcher links this component…" | `without-launcher.png` |

Also run the same day, all green:

- `cargo test --workspace` — 42 tests; new: an argument is offered only expressions of its
  type (`SharedString` takes text, not an int as a text node would), and a prop read only by a
  component argument counts as used and cannot be removed (Red probe: with component
  arguments left out of `unused_props`, the test fails). The registry test now asserts one
  problem for a refusal repeated by a `repeat`.
- `cargo clippy --workspace --all-targets`, `cargo fmt --check`, `shellcheck` + `shfmt`.
- The example's launcher regenerated and built: `register` now carries each argument's type.

## How the panel knows the types

`shitae-launch` already scanned each component's signature to write its adapter; it now also
writes the argument names and their document types into the `register` call. The registry
keeps them, and the panel asks it. Without a launcher nothing in the process knows the Rust
function, so the panel falls back to the keys the document sets and says so.

| Rust type | Offered as |
|---|---|
| `SharedString`, `String` | text expressions only (`BindingRole::TextOnly`) |
| `bool` | conditions, `!` included |
| `i64` | int expressions |

## Found by running it

- **A refusal inside a `repeat` was listed once per item.** Unsetting `recommended` showed the
  same sentence three times under the canvas. The renderer now drops a problem it already
  reported, keeping the order.

## Gaps, named

- ~~**`shitae-gen` still refuses component nodes.**~~ Closed the same day
  ([`m3-equivalence/`](../m3-equivalence/README.md#extended-2026-12-19-a-rust-component)).
- An argument the document sets but the signature lacks is listed with a note and Unset,
  not flagged by the check: the check runs on the document alone, without the registry.
- The option row's "Recommended" tag overlaps a long label (`label-bound.png`). That is the
  example component's own layout, not the editor's.
