# Interface builders: what exists, and what Shitae should take from it

Surveyed 2026-12-19 from official documentation, release notes and, for the GPUI builders,
their READMEs, docs and source (shallow clones, read, **never built or run**). It answers the
gap left by the one "prior art" paragraph of [`PROPOSAL.md`](PROPOSAL.md).

## Summary

1. **Shitae is not the first GPUI designer.** The proposal said no tool lets you drag elements
   and get GPUI Rust back. That was wrong: at least three do, and a fourth renders its file at
   runtime. All are young (18 stars at most).
2. **What we did not find in any of them**: a gallery of every state drawn from fixtures, a
   pixel test between canvas and generated code, hot patching of the project's own Rust
   components, and support for Zed's `ui` crate. The last one is milestone M6, so **M6 is what
   justifies Shitae**, more than further editor features.
3. **The main decisions hold.** Declarative file as the source, one-way generation and flex
   dragging are what most mature native tools settled on.
4. **One defect found on the way, fixed the same day**: Shitae ignored unknown fields silently,
   the behaviour that made GNOME developers advise against Glade.

## GPUI builders (direct competitors)

| | Source of truth | Output | Targets | Notable | Licence · age |
|---|---|---|---|---|---|
| [Tailor](https://github.com/wess/tailor) 0.4.3 | `.tailor` (JSON) | Rust you own, or a whole crate | `guise` on gpui 0.2; `gpui-kit` as catalog and generator only, not on the canvas | Action bodies written in the tool; a compiler error selects the component that caused it; MCP server; flow and free-form containers | MIT · 2026-09, last push 2026-11-03; releases ship a macOS `.dmg` only |
| [GPUI Forge](https://github.com/skamansam/gpui-forge) | `.forge.yaml` | Runtime rendering, or Rust with `--codegen` | `gpui-kit` by default, other GPUI forks, iced, ratatui | Studio, web editor (WASM), two-way source pane, writer that tries to keep comments. Its author calls it "vibecoded" | Apache-2.0 · 2026-10, pushed 2026-12-18 |
| [GPUI Studio](https://github.com/themixednuts/gpui-studio) | RON component graph | GPUI builder chain, or HTML/CSS/RON | Its own catalog, through `gpui-mcp` | One graph, two projections; arbitrary user Rust is left outside | Apache-2.0 · 2026-08, pushed 2026-10-02 |
| [Kit Designer](https://github.com/antipro/KitDesigner) | `.gxml` (XML) | **No Rust**: the app loads the file through `gxml-render` | `gpui-kit` 0.13, 99 components | Closest to JavaFX Scene Builder, with CSS stylesheets | Apache-2.0 · 2026-11-30, pushed 2026-12-19 |

Also seen: `ugur-murat-alt/figma-rust` (compiles Figma exports to GPUI, no visual editor yet)
and `bajrangCoder/gpui-builder` (dead since 2024-07, could not export).

"Not found" in the summary means a text search of their documentation and source, not a trial.

**A second search the same day found more**, `maxx` above all: it has no format of its own, reads
the Rust back with `syn` between two markers, and carries every call it does not know unchanged.
So "parsing Rust back works only for a tool that owns a fixed shape" (see *Avoid*, below) has a
working counterexample for GPUI's builder chains. Tried the same day, it kept the code but could not
draw its dynamic parts, and refused to save a view holding a comment. The trial and the list are in
[`TOOLKITS.md`](TOOLKITS.md#gpui-designers-oldest-first).

## Native toolkits

| Tool | Source of truth | Code relation | Lesson |
|---|---|---|---|
| **Qt Widgets Designer** | `.ui` XML | One way: `uic` writes a class that user code wraps | A custom widget is either a plugin (drawn for real) or *promoted*: a stock widget stands in and only the generated code names the real class. Shitae has both: launcher and placeholder |
| **Qt Design Studio** | `.ui.qml`, a QML subset | The file is the code | It forbids JavaScript blocks, signal handlers and any binding that is not a pure expression. Same line as Shitae's small expression language |
| **Glade** (GTK 3) | XML | Loaded at runtime | Ended 2022-08-10. It **rewrote files and removed properties it did not know**, so people stopped trusting it |
| **Cambalache** (GTK 3/4), 1.2 of 2026-10-14 | SQLite model, exports GtkBuilder XML and Blueprint | Loaded at runtime | The canvas is a **separate process**, so a widget that aborts does not take the editor down, and one editor serves two GTK versions. Took five years to reach 1.0. LGPL-2.1 |
| **WinForms** | The generated C#/VB itself | Round trip, by interpreting `InitializeComponent` | Works because the tool owns one method of a fixed shape. The .NET designer also moved **out of process**, because two runtimes cannot share one |
| **WinUI 3 / Avalonia** | XAML | Same file | WinUI 3 has **no drag-and-drop designer**: Microsoft points to Hot Reload and live inspection. `d:` design-time data is the equivalent of fixtures |
| **JavaFX Scene Builder** 27 (2026-11-20) | FXML | Loaded at runtime | Still released; BSD. The model Kit Designer and Ruxel cite |
| **IntelliJ GUI Designer** | `.form` | One way, into a method marked "do not change" | A hand edit is overwritten at the next compile. Shitae's `--check` reports it first |
| **wxFormBuilder** | Project file | One way; user class derives from the generated one | Its maintainer advises against the feature that updates user files: "kind of fragile" |

## Code-first previews, games, web, embedded

| Tool | Lesson |
|---|---|
| **SwiftUI in Xcode** | Source is the truth and the inspector edits it. Viable for the language's owner; canvas shows **variants side by side**: light/dark, text size, orientation |
| **Jetpack Compose** | `@PreviewParameter` draws one preview per sample value, the same idea as the States gallery; multipreview adds theme, font scale and screen size |
| **Flutter** | Widget Previewer plus a Property Editor that writes constructor arguments to the source. FlutterFlow allows raw extra properties, but **they do not appear on its canvas** |
| **Godot / Unity UI Builder** | In a Godot container a child cannot be positioned by hand, the rule Shitae chose. Unity stores bindings in the UXML file |
| **Slint** | Drags and property edits become text edits on the `.slint` file; preview data is editable and can be saved as JSON |
| **LVGL Pro** | XML to C; developers build components, others assemble them by dragging |
| **ImRAD** (Dear ImGui) | Parses back the C++ it generated, between comment markers. GPL-3.0 |
| **Plasmic** | Generates a presentational file it owns and a wrapper you own: Shitae's `Props` + function split |
| **Onlook** | Tags each DOM node with its source position and writes the edit to the JSX. Needs an element-to-source map |
| **Penpot** | Open design tool with real Flex/Grid, variants and W3C design tokens |
| **Rust, other toolkits** | `egui-rad-builder` (JSON to egui code); Ruxel Studio (`.rux`, VS Code, for iced, egui, Slint and Dioxus — not GPUI) |

## What it means for Shitae

**Keep**: file as the source, one-way Rust, flex dragging, small expressions, the fixture
gallery and the pixel test.

**Take**, in order of value for effort:

| | Idea | From | Why |
|---|---|---|---|
| 1 | Refuse unknown fields instead of ignoring them; keep comments on save | Glade, Forge | **Done 2026-12-19.** `shitae-gen` had accepted a node with `future_field: "x"`, which a save would have erased. Unknown fields are now an error, and comments stay beside the item they described |
| 2 | Canvas in its own process | Cambalache, WinForms | A crashing component would not lose the editor's work. **Measured 2026-12-19**: about 10 ms per frame through a pipe, and a new canvas 0.3 s after a crash ([`spikes/CANVAS-PROCESS.md`](spikes/CANVAS-PROCESS.md)). Not needed for M6, whose blocker fell another way ([`spikes/M6-ZED-GPUI.md`](spikes/M6-ZED-GPUI.md)) |
| 3 | Theme, width and text size as a second axis of the States gallery | Xcode, Compose | The gallery already draws every fixture |
| 4 | A compile error selects the node that produced it | Tailor | Nodes have stable ids and the generator knows the line it prints |
| 5 | An MCP server over the document commands | Tailor, GPUI Studio | Edits are already commands with undo, so an agent could draw and the operator review |

**Avoid**: parsing Rust back (it works only for a language's owner or a tool that owns a fixed
shape); raw code in the document that the canvas cannot draw (FlutterFlow), which would break
the pixel test; growing a widget catalog against the `gpui-kit` builders.

## Not verified

- None of the builders was run. Feature claims are the projects' own.
- How Qt Designer draws a promoted widget, and its module licence: the pages read do not say.
- Forge's documents disagree on `for`/`if`: a tutorial teaches them, the reference calls them
  reserved.

## Sources (read 2026-12-19)

- GPUI: the repositories linked above; Tailor's `docs/{codegen,libraries,canvas,state}.md`;
  Forge's `docs/design/canvas-embedding.md` and `docs/reference/`.
- Qt: https://doc.qt.io/qt-6/designer-using-custom-widgets.html · https://doc.qt.io/qt-6.5/designer-using-a-ui-file.html · https://doc.qt.io/Qtdesignstudio/creator-quick-ui-forms.html
- GTK: https://blogs.gnome.org/gtk/2026/03/20/cambalaches-first-major-milestone/ · https://blogs.gnome.org/xjuan/2026/10/14/cambalache-1-2-released/ · https://glade.gnome.org/news.html · https://blogs.gnome.org/christopherdavis/2020/11/19/glade-not-recommended/
- .NET: https://devblogs.microsoft.com/dotnet/winforms-codegen-update/ · https://learn.microsoft.com/en-us/dotnet/desktop/winforms/controls-design/designer-differences-framework · https://learn.microsoft.com/en-us/windows/apps/develop/ui/xaml-runtime-design-tools · https://docs.avaloniaui.net/docs/app-development/xaml-preview-and-design-settings
- Java, wx: https://gluonhq.com/products/scene-builder/ · https://www.jetbrains.com/help/idea/gui-designer.html · https://github.com/wxFormBuilder/wxFormBuilder/discussions/866
- Mobile: https://developer.apple.com/tutorials/swiftui/creating-and-combining-views · https://developer.apple.com/documentation/xcode/creating-your-app-s-interface-with-swiftui · https://developer.android.com/develop/ui/compose/tooling/previews · https://docs.flutter.dev/tools/property-editor · https://docs.flutterflow.io/resources/ui/widgets/properties
- Games, embedded: https://docs.godotengine.org/en/stable/tutorials/ui/gui_containers.html · https://docs.unity.com/en-us/engine/6000.6/manual/best-practice-guides/bpg-uiad-index/data-binding · https://lvgl.io/docs/pro/editor/overview
- Rust, web: https://github.com/slint-ui/slint/blob/master/CHANGELOG.md · https://github.com/tpecholt/imrad · https://github.com/c0mbit/ruxel-studio · https://github.com/timschmidt/egui-rad-builder · https://docs.plasmic.app/learn/codegen-components/ · https://github.com/onlook-dev/desktop/wiki/Architecture
- Penpot only through a third-party comparison: https://ossalt.com/guides/best-open-source-alternatives-to-figma-2026
