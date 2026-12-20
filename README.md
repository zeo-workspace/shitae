# Shitae (下絵)

A visual designer for [GPUI](https://gpui.rs): design a view, see all its states at once, and get
the GPUI Rust for it. 下絵 is the sketch a painter makes before the painting.

**Status: proof of concept (0.0.x).** The file format, the generated code and the commands will
change, without migration, until 0.1.0.

```bash
shitae                                              # the start screen: new, open, recent
shitae view.shitae                                  # the editor
shitae-gen view.shitae --out view.rs                # the Rust; --kit zed for Zed's controls
shitae-gen view.shitae --out view.rs --check        # is view.rs what the design generates?
```

To try it, open Shitae from the applications menu and choose "Question card" on the start screen.

- `shot/` has `shitae-shot`, which draws every state of a design to PNG files with no window, and
  says which ones changed. Build it from source: `cd shot && cargo build`.
- The `.shitae` file is the source; the Rust is generated from it, one way.
- Building needs Rust 1.100 or newer, Linux, X11 or Wayland, and a GPU that Vulkan or OpenGL ES can drive.
- [`docs/`](docs/README.md): how it works, what is proven, and
  [how it compares](docs/TOOLKITS.md) with other toolkits and designers.

Apache-2.0. `kit-zed/` and `spike-zed-gpui/` link Zed's GPL code and are
GPL-3.0-or-later (`LICENSE-GPL` in each).
