# M6 blocker — Shitae on Zed's GPUI: result

Run 2026-12-19 on this host (Gentoo, x86_64), on a private Xvfb display, by
[`spike-zed-gpui/run-spike.sh`](../../spike-zed-gpui/run-spike.sh). Evidence:
`spike-zed-gpui/evidence/` (`build.log`, `tree.txt`, `app.log`, `editor.png`).

**Question.** A component's element must be the editor's own GPUI type, so one program can
hold only one GPUI. Shitae asks crates.io for `gpui =0.3.0`; Zeo builds the patched copy in
its tree. Can Shitae be built on that copy and draw Zed's `ui` components?

**Verdict: yes, with no change to Shitae.** The tree's copy also calls itself 0.3.0, so a
`[patch.crates-io]` pointing at it satisfies `=0.3.0`.

| Check | Result |
|---|---|
| Build: Shitae + Zed's `ui` and `theme`, Zeo 0.64.0's tree (Zed `82c2690b`) | 53 s the first time, 8 cores (`build.log` is from a later, incremental run) |
| GPUIs in the graph (`cargo tree -i gpui`) | one, the tree's |
| Drawn in Shitae's canvas (`editor.png`) | one `ui::Label`, two `ui::Button`s, inside a Shitae card |
| Components that returned an error, app state | 0, still running |

## What M6 has to add

- **A setup hook in `shitae::run`.** Zed's components need a theme set on `&mut App` before
  the first draw, and a launcher has no place to do it. The spike does it at the first render.
- **Assets and fonts.** Not loaded here, so an icon would be missing.
- **The patch written by `shitae-launch`.** The spike wrote it by hand.
- **A license line.** A program linking `ui` is GPL-3.0-or-later. Shitae's own crates stay
  Apache-2.0; only the launcher and `shitae-kit-zed` are GPL.

## Not covered

- Hot patching with this GPUI (M5 proved it on the crates.io one).
- A real Zeo card, Zeo's real theme settings, Wayland.
- A tree whose GPUI is no longer 0.3.0: the patch then stops matching and cargo falls back to
  crates.io with a warning, which brings back two GPUIs. `tree.txt` is the check for that.
