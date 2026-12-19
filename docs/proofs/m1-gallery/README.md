# M1 — the States gallery: proof

Run 2026-12-18 by [`scripts/m1-proof.sh`](../../../scripts/m1-proof.sh) on a private Xvfb
display (`:88`), the app started with an allowlisted environment. GPUI 0.3.0 from crates.io.

**Verdict: done.** A hand-written document draws all six states of mockup 02, an edit is on
screen without a compile, and a broken save neither crashes the app nor blanks the canvas.

| Check | Result | Evidence |
|---|---|---|
| `examples/question_card.shitae` draws the six fixtures of mockup 02 | 6 cards, 21 nodes, 0 warnings | `gallery.png`, `app.log` |
| A save is redrawn without a compile | 104 ms and 206 ms on two runs (the app polls every 200 ms, so ≤ 0.2 s + a frame) | `after-edit.png` ("Claude asks you"), `timings.txt` |
| A save that breaks the RON | the error is shown with its line and column; the last good document stays; the app keeps running | `broken-save.png`, `reload_failed` in `app.log` |

Also run the same day, all green:

- `cargo test --workspace` — 12 tests: the example is valid and every fixture fits its
  schema; printing is canonical and round-trips; a newer format, duplicate ids, wrong types
  and an out-of-scope loop variable are reported; expressions parse, type-check and
  evaluate (with `&&`/`||` short-circuit); every fixture draws with no problem; an
  out-of-range index is a reported problem, not a crash; the spacing table matches GPUI's
  suffix rule.
- `cargo clippy --workspace --all-targets` (with `unwrap_used`/`expect_used` denied),
  `cargo fmt --check`, `shellcheck` + `shfmt` on the script.
- `gitleaks dir` on `crates/`, `examples/`, `scripts/`, `docs/`, `Cargo.toml`,
  `Cargo.lock`: no leaks.
- `osv-scanner --lockfile Cargo.lock` (642 packages) and `cargo audit`: 0 vulnerabilities;
  5 **unmaintained** warnings, all transitive through gpui 0.3.0 and none with a fix —
  `paste` (RUSTSEC-2024-0436), `ttf-parser` via `cosmic-text` (RUSTSEC-2026-0192),
  `zbus_names`/`zvariant`/`zvariant_derive` via `accesskit` (RUSTSEC-2026-0370/0371/0372).

## Not covered

- Pixel equality between this interpreter and generated code — that is M3's test.
- Wayland and a real GPU (Mesa falls back to software rendering on Xvfb).
- RON comments are lost when Shitae saves (serde does not carry them); M1 never saves.
