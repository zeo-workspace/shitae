# M6, first part: the Zed kit — proof

Run 2026-12-19 by [`scripts/kit-zed-proof.sh`](../../../scripts/kit-zed-proof.sh) on a private
Xvfb display, built on Zeo 0.64.0's tree (Zed `82c2690b`).

[`kit-zed/`](../../../kit-zed/) is Shitae's editor with Zed's design system: One Dark's color
tokens, Zed's fonts and icons, and `label`, `icon`, `button`, `icon_button` from Zed's `ui`.
It is GPL-3.0-or-later and a workspace of its own, so Shitae itself stays Apache-2.0.

**Test piece:** Zeo's "Context Usage" card, redrawn as
[`context_usage.shitae`](../../../kit-zed/examples/context_usage.shitae) in its four states
(`states.png`). The real one, for comparison:
`docs/assets/zeo-6.34-context-card-2026-11-15/c2-card.png` in the hub. Compared by eye here.

## Closed the same day

The bar, a color per category, the shadow, the small radius, the hover and the generated Rust were
missing from the first run. They are in the document format and the generator now, and the card is
compared with Zeo's by pixel in [`m6-equivalence/`](../m6-equivalence/README.md).

## Not covered

- The inspector has no controls for the new styles (share of the parent, palette color, shadow,
  hover): it shows them, and they are edited in the `.shitae` file.
- Hot patching, Wayland, a tree whose GPUI is not 0.3.0 (`build.sh` stops if two GPUIs appear).
