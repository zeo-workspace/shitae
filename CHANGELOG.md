# Changelog

All notable changes to Shitae are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
