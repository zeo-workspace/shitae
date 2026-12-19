# Changelog

All notable changes to Shitae are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.2] — 2026-12-19

### Added

- **Start screen**: `shitae` without a file opens a window to start a new design (empty screen,
  question card or message list), open one, or go back to a recent one. It used to print a usage
  error and leave.
- **Desktop entry**: Shitae is in the applications menu, with an icon, and `.shitae` files open with
  it.
- **Open another design** from the editor: `ctrl+o`, or a click on the name 下絵 Shitae.
- `shitae --help` and `shitae --version`.
- **Margins, minimum and maximum sizes, and scrolling**, in the inspector's new Margin and Limits
  sections, on the canvas and in the generated code. `examples/message_list.shitae` shows them.

### Changed

- A design without its `.fixtures.ron` file opens with one empty example. It used to be refused.
- The States gallery keeps hover and scroll apart per state.

### Fixed

- **Words typed in a bound text field become text**: `Skip` was refused as an unknown name because
  it had no quotes. `bind` on a fixed text no longer fails either: it keeps the words, quoted.

## [0.0.1] — 2026-12-19

A proof of concept, packaged so it can be tried: `shitae`, the editor, and `shitae-gen`, the Rust
generator. The document format and the generated code will change before 0.1.0.

### Added

- **Editor**: layers, live canvas, inspector, drag and drop, variants, undo and redo, save with
  comments kept.
- **States gallery**: every state of a view side by side, drawn from sample data.
- **Bindings**: texts, conditions and lists tied to the view's data, offered from type-checked
  options.
- **Recovery**: unsaved edits survive a crash and are offered at the next start.
- **`shitae-gen`**: plain GPUI 0.3 code, or Zed's own controls with `--kit zed`; `--check` finds
  generated files that are stale or were edited by hand.

### Known limits

- `shitae-launch`, which draws a project's own Rust components live, works from a source checkout
  only and needs `dx`.
- Share-of-parent widths, palette colors, shadow and hover are shown in the inspector but edited in
  the `.shitae` file.
