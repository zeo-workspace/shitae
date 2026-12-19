# M0 — GPUI hot reload on Linux: result

Run 2026-12-18 on this host (Gentoo, x86_64, rustc 1.100.1), on a private Xvfb display
(`:87`), by [`spike-hot-reload/run-spike.sh`](../../spike-hot-reload/run-spike.sh). Evidence:
[`spike-hot-reload/evidence/`](../../spike-hot-reload/evidence/) — `dx.log`, `timings.txt`,
`before.png`, `after.png`.

**Verdict: it works.** A `render` edit reached the running window in about a second without
restarting the app, with GPUI taken from crates.io — the dependency a standalone Shitae
would have.

| Setup | |
|---|---|
| GPUI | `gpui = "=0.3.0"` with feature `hot-reload`, `gpui_platform = "=0.3.0"` (x11, wayland), from crates.io |
| Tooling | `dx` 0.7.10 (`cargo install dioxus-cli --version 0.7.10 --locked`, the version GPUI pins) |
| Command | `dx serve --hot-patch --platform linux --interactive false` |
| App code | none for hot reload: GPUI routes every view render through `subsecond::HotFn` |

| Measured (last run) | |
|---|---|
| First build + first render | 71 s cold (the very first run), 12–14 s with the build cached |
| dx's own patch time | 381–439 ms ("Hot-patching: … took") |
| Edit saved → window drew the new text | ≈ 1.0 s (1003–1009 ms over four runs; the script polls once a second, so this is an upper bound) |
| Full rebuilds triggered by the edit | 0 (`full_builds=1` is the initial build, `hot_patches=1`) |

How "drew" is proven: the view logs one JSON line per render carrying the label it drew; the
patched label appears in `dx.log` right after the patch, and `after.png` shows it on screen.

## Learned on the way

- `cx.open_window` returns a `Task` in gpui 0.3.0 (the Zed clone of 2026-11-14 returns a
  `Result`) — GPUI's crates.io API is already drifting from the Zed tree Shitae's notes
  were read in.
- **`dx` writes its whole environment to `target/dx/.captured-args/*.json` in plain text.**
  The first runs captured 169 variables, `ANTHROPIC_API_KEY` and `ANTHROPIC_AUTH_TOKEN`
  among them (found by `gitleaks dir`; the file was deleted). `target/` is gitignored, so
  nothing reached git, but the key sat on disk. The script now starts `dx` under `env -i`
  with an allowlist; the capture dropped to 36 harmless variables and `gitleaks` is clean.
- `dx` does not stop the app it launched when it is killed; the script kills it by path.
- Mesa warns that Xvfb lacks DRI3 and falls back to software rendering; harmless here.
- `target/` reaches 7.4 GB (debug GPUI, fat build): disposable, gitignored.

## Not tested

- A change Subsecond cannot patch (a struct's fields, a signature): expected to need a
  rebuild — not exercised.
- A component in a *second* crate of a workspace (what Shitae's project launcher needs).
- Wayland, and a real GPU.
- Many patches in one session (Graham-04's fork caps it at 256 patches / 64 MiB, hinting at
  a leak).
