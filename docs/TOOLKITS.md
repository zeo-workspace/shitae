# Toolkits and designers compared

Surveyed 2026-12-19 from crates.io, each project's README, changelog or documentation, and
GPUI 0.3.0's source. **Nothing here but Shitae was run**: a "yes" is the project's own claim.
"—" means not stated where we looked, which is not the same as "no". The earlier
[`PRIOR-ART.md`](PRIOR-ART.md) covers what Shitae takes or avoids from each designer.

## Summary

1. **GPUI is now a reasonable base**: desktop, web and accessibility, Apache-2.0. Its weak points
   are mobile and a pre-1.0 API that breaks between releases.
2. **For a mature visual designer, Qt is still ahead**: any widget, signals, animation, every
   platform. Slint has the best one among Rust toolkits, and it is official.
3. **Shitae cannot build a whole application yet.** It designs the presentational part of a view:
   cards, rows, panels, lists. What it does that we did not find elsewhere is prove that the
   generated Rust draws exactly what the canvas shows, in every state.
4. **Nine other GPUI designers exist**, all older than Shitae. Several have what it
   lacks, starting with input controls.

## Toolkits

| | Version | Desktop | Web | Mobile | Reload while running | Screen readers | Visual designer | Licence |
|---|---|---|---|---|---|---|---|---|
| **GPUI** | 0.3.0, pre-1.0 | yes | yes | iOS experimental; Android — | Rust, debug builds | AccessKit, element by element | third parties, young | Apache-2.0 |
| **Slint** | 1.19.1 | yes | yes | Android, iOS | `.slint` files | yes | **official**, in its live preview | GPL-3, royalty-free or paid |
| **egui** | 0.38.1 | yes | yes | Android | — | AccessKit | third party | MIT / Apache-2.0 |
| **iced** | 0.14.0 (2025-12), "experimental" | yes | yes | — | Rust | **open request** (#552) | third party | MIT |
| **Dioxus** | 0.7.10 | yes, in a webview | yes | Android, iOS | markup; Rust experimental | the webview's | — | MIT / Apache-2.0 |
| **Tauri** | 2.13.1 | yes, in a webview | — | Android, iOS | the web stack's | the webview's | any web tool | MIT / Apache-2.0 |
| **Freya** | 0.5.4 | yes | — | Android, contributed | yes | AccessKit | — | MIT |
| **Xilem / Masonry** | 0.5.0, "experimental" | yes | own backend | Android view | — | AccessKit | — | Apache-2.0 |
| **Floem** | 0.2.0 (2024-11) | yes | — | — | — | on the main branch, not released | — | MIT |
| **Vizia** | 0.5.0 | yes | — | — | stylesheets | AccessKit | — | MIT |
| **Makepad** | 1.0.0 (2025-05) | yes | yes | Android, iOS | its UI language | — | Studio: runs and inspects | MIT / Apache-2.0 |
| **GTK 4** (gtk4-rs 0.11.5, Relm4 0.11) | GTK 4.25 | Linux first | — | — | — | yes | Cambalache | LGPL-2.1+ |
| **Qt 6.12** from Rust (CXX-Qt 0.10; Qt Bridge, preview) | 6.12 LTS | yes | yes | Android, iOS | QML tools | yes | **Widgets Designer, Design Studio** | LGPL-3 / GPL-3 / paid |
| **Flutter** (Dart, for reference) | 3.50 | yes | yes | Android, iOS | yes | yes | Property Editor; FlutterFlow | BSD-3 |

Qt from Rust needs a C++ toolchain. The Qt Bridge supports Linux x86_64 and Windows x64, macOS as
experimental, and is planned to leave preview in the first quarter of 2027.

## GPUI designers, oldest first

Every one found by searching GitHub, GitLab, crates.io, `awesome-gpui` and the web on 2026-12-19.
From each README, documentation and source; three were also run, see
[Three of them, tried](#three-of-them-tried-2026-12-19). **All nine are older than Shitae**
(first code 2026-12-18; ForgeUI by one day).

| | Since · last push | Source of truth | Output | Controls on its canvas | State |
|---|---|---|---|---|---|
| [gpui-builder](https://github.com/bajrangCoder/gpui-builder) | 2024-06 · 2024-07 | — | none | few | abandoned |
| [GPUI Studio](https://github.com/themixednuts/gpui-studio) | 2026-08-03 · 2026-10 | component graph (RON) | GPUI chain, or HTML/CSS/RON | 17 recipes of its own | no release |
| [maxx](https://github.com/nseaSeb/maxx) 0.3.2 | 2026-08-24 · 2026-09 | **the `.rs` file itself** | the same file, between two markers | `gpui-component` 0.5 | `cargo install maxx` |
| [figma-rust](https://github.com/ugur-murat-alt/figma-rust) 0.4.0 | 2026-08-25 · 2026-10 | a Figma file | Rust | no editor yet | compiler only |
| [Tailor](https://github.com/wess/tailor) 0.4.3 | 2026-09-04 · 2026-11 | `.tailor` (JSON) | Rust, or a whole crate | `guise`, 130+ | macOS app; 18 stars |
| [GPUI Kit Canvas](https://github.com/JetSquirrel/gpui-kit-canvas) | 2026-09-04 · 2026-09 | the browser's storage | **a prompt** for an AI tool, no code | web drawings of 66 `gpui-kit` parts | runs in a browser; 27 stars |
| [GPUI Forge](https://github.com/skamansam/gpui-forge) 1.1.10 | 2026-10-25 · 2026-12 | `.forge.yaml` | loaded at run time, or Rust | ~60, `gpui-kit` | Linux, macOS, Windows, web; very active |
| [Kit Designer](https://github.com/antipro/KitDesigner) 0.11.0 | 2026-11-30 · 2026-12 | `.gxml` (XML) | loaded at run time, no Rust | 99, `gpui-kit` | Linux, macOS, Windows; very active |
| [ForgeUI](https://github.com/jotaemeiuy/forgeui) | 2026-12-17 · 2026-12 | JSON | Rust, planned | 5 | first commit: cannot save or export |
| **Shitae** 0.0.2 | 2026-12-19 | `.shitae` (RON) | Rust, one way | plain GPUI, or 4 of Zed's | proof of concept |

### Feature by feature

| | Shitae | maxx | Tailor | Forge | GPUI Studio | Kit Designer | GPUI Kit Canvas | M3E Canvas |
|---|---|---|---|---|---|---|---|---|
| Drag and drop, undo | yes | yes | yes | yes | yes | yes | yes | yes |
| Input fields, checkboxes, dialogs… | **no** | yes | yes | yes | few | yes | yes, drawn for the web | yes, Material 3 |
| Keeps Rust written by hand | in other files | **in the same file** | in its document | hooks | — | handlers in the app | no code | no code |
| Opens a view written by hand | no | **yes** ("adopt") | — | — | — | — | — | — |
| Builds and runs the app from the tool | no | yes | **yes, errors select the component** | preview | — | preview | click-through preview | click-through preview |
| Screen sizes on the canvas | no | — | — | — | yes | yes | window sizes | phone and desktop |
| A project's own Rust components | **drawn live, hot-patched** | offered when their shape is simple | composed in the tool | adapter crates | no | — | no | no |
| Repeats and conditions drawn on the canvas | yes | **no, tried**: hidden or a grey box | — | **yes, tried** | states | no, tried | table rows typed in | — |
| Every state side by side | **yes** | not found | not found | not found | not found | not found | not found | not found |
| Canvas and generated Rust compared pixel by pixel | **yes** | not found | not found | not found | not found | no Rust | no code | no code |
| Zed's own controls (`ui` crate) | **yes** | not found | not found | not found | not found | not found | no | no |
| An AI agent can drive it (MCP) | no | — | yes | — | yes | headless check | — (AI notes, own key) | **yes** |
| Links between screens | no | — | — | — | — | — | **yes** | **yes**, with transitions |
| Output | Rust | the same `.rs` | Rust | run time, or Rust | GPUI chain | run time | a prompt | a prompt |

"Not found" is a text search of their documentation and source, not a trial; "tried" was seen
running. `figma-rust` also
compares pixels, between the Figma design and the GPUI result.

### Sketch to prompt: M3E Canvas and its GPUI fork

Read, not run. [M3E Canvas](https://github.com/lnkiai/m3e-canvas) 1.0.0 (2026-11-23, MIT, 11,200 stars)
draws Material 3 screens in the browser, links them, and writes a **prompt** that an AI coding tool
turns into an app, for Android or the web. Its MCP server lets an agent draw the screens and hand
back a link. It does not target GPUI.

[GPUI Kit Canvas](https://github.com/JetSquirrel/gpui-kit-canvas) is a fork of it for `gpui-kit` desktop
windows: 66 parts, 33 themes, 101 icons, sizes taken from the kit's source, and a script that checks
that every component named exists. Last push 2026-09-06, so it predates `gpui-kit` 1.0 and the MCP server.

Neither proves that the app looks like the sketch: the result depends on the model that reads it.

### gpui-kit is the library, not a designer

[`gpui-kit`](https://github.com/longbridge/gpui-kit) 1.0.0 (2026-12-14, Apache-2.0, 23,500 stars, on GPUI 0.3.0)
is what Forge, Kit Designer and GPUI Kit Canvas draw with: 75+ controls, virtual tables and lists,
a code editor, docks, charts, AccessKit, WebAssembly, and panels scripted in JavaScript. Its
inspector edits the style of an element in a running app, but there is no drag-and-drop designer.

### Three of them, tried (2026-12-19)

The same question card (title, list of options, two buttons, one comment) written in each tool's
format, opened off-screen on Linux, one text changed in the window, then saved.

| | maxx 0.3.2 | Forge 1.1.10 | Kit Designer 0.11.0 |
|---|---|---|---|
| Draws the card | in part: a title read from a field is blank, `.when` and `.children` are missing, an `if` is a grey "Rust code" box | yes, with the loop and the condition | yes; `{who}` shows as written, and the options were written out by hand |
| Click on a button in the canvas | not tried (selected in the tree) | runs its action instead of selecting it | selects it, with a breadcrumb and a resize handle |
| The edit | drawn at once | **not drawn**: the field opens empty for text in the short form (`Label: text`), and the edit adds a second `text:` the canvas ignores | drawn at once |
| The file after the save | the label and the layout of some lines; the hand-written logic is intact | one line added, nothing else touched | the label, and elements moved to lines of their own |
| A comment inside the view | **the save is refused** ("saving would lose it") | kept | **deleted**, without a warning |
| A misspelled theme colour | not tried | accepted by `forge check` | accepted by `--check` |
| Generated Rust | the file itself | data for its run-time library, not view code (read, not compiled) | none |

Conditions that matter when reading this:

- maxx needed the NVIDIA driver to draw on a virtual display, and its shortcuts (`super+s`, no
  `ctrl+s`) work only when the window has the focus. Its own backlog says nobody had run it on Linux.
- maxx's reader and writer, called as a library, did carry both comments through. The refusal is a
  check in front of the save; its README says comments survive.
- Only this card was tried, once per tool; a larger view could behave differently.
- `shitae-gen` refuses the same two typos, a theme colour and a field name, and says which word is wrong.
  Forge was given the colour only and an unknown loop variable; Kit Designer accepted both of its typos.

What this says about Shitae:

- **For an ordinary GPUI app, others are ahead today**: maxx, Tailor, Forge and Kit Designer have
  the controls Shitae lacks, and most can be installed on more than Linux.
- **What only Shitae was found to have** is the states gallery, the pixel comparison of its own
  output, and Zed's controls. The last is what Zeo needs.
- **maxx answers the question Shitae gave up on**: Rust can be the source when the tool keeps every
  call it does not understand. Tried, it has a price: what it does not understand it cannot draw,
  so a card made of sample data and conditions, Shitae's main case, is mostly blank.

## Designers for other Rust toolkits

| | For | Output | State |
|---|---|---|---|
| Slint live preview | Slint | edits the `.slint` file | official, the most mature |
| [egui-rad-builder](https://github.com/timschmidt/egui-rad-builder) | egui | egui code | since 2025-10; 89 stars |
| [RohKai](https://github.com/zipo214/RohKai-UI) 0.2.0 | egui | a whole project | since 2026-05; Windows builds |
| [UIdeCraft](https://github.com/FeBeSoft/uidecraft) | egui | egui code | announced, code not published |
| [Slint Visual Editor](https://github.com/robalexander1234/slint_editor) | Slint | `.slint` and a project | since 2026-07, ten days of work |
| [Ruxel Studio](https://github.com/c0mbit/ruxel-studio) 0.6.1 | iced, egui, Slint, Dioxus | `.rux` | since 2026-11, inside VS Code; active |
| [druid-xml-design](https://github.com/markijohn/druid-xml-design) | Druid | XML | abandoned in 2023 |

Design tools written with GPUI, which draw pictures of interfaces and not GPUI views:
[Rovar](https://github.com/cradiy/rovar) (119 stars), Fanta, Freegma, Figcraft.

## Mature designers, for reference

| | Shitae | Qt Designer / Design Studio | Slint live preview | Cambalache (GTK) |
|---|---|---|---|---|
| Draws the toolkit's own controls | Zed's 4, or plain GPUI | all | all | all |
| Output | Rust, one way | C++/Python class, or QML | edits the `.slint` file | XML loaded at run time |
| All states side by side, from sample data | **yes** | a states view in Design Studio | editable sample data | — |
| Your own components drawn live | yes, Rust, hot-patched | plugin | yes, `.slint` | — |
| Event logic | handler names only | signals and slots | in `.slint` | signal names |
| Animation | no | yes | in code | — |
| Runs on | Linux | desktop | desktop, browser | Linux |
| Age | days | decades | years | years |

## What Shitae can do today, and where it stops

| Area | Now | Limit |
|---|---|---|
| Layout | row, column, gap, padding, margin, width and height with minimum and maximum, scroll, grow, align, justify | no grid, wrap or absolute position; the view's root cannot scroll; no visible scrollbar |
| Style | background, border, radius, shadow, text color, size and weight, hover; theme or fixed colors | no gradient, opacity, image, animation, per-corner radius; no focus or pressed style |
| Text | fixed or bound | one style per text; no italics, alignment, ellipsis or links |
| Data | text, yes/no, integer, list of records | no decimals, dates or enums; expressions compare and read, they do not compute |
| Repeats and conditions | any node, per item, with variants | lists are drawn whole: long ones need a virtualized list, written in Rust |
| Controls | Zed kit: label, icon, button, icon button | **no input field, checkbox, select, menu, tab or dialog**: bring them as Rust components |
| Accessibility | labels on the Zed kit's icon buttons | nothing else writes roles, although GPUI 0.3 has them |
| Screens | one view per file | no navigation, no view inside a view, no window |
| Themes and languages | theme tokens; texts stay where Zeo's translation finds them | one theme at a time in the gallery |
| Platforms | editor on Linux, X11 and Wayland | macOS and Windows never tried |

Good for: cards, rows, status panels, lists, confirmations — what Zeo's agent panel is made of.
Not yet for: forms, settings pages, anything a user types into, or an application's main window.

## What would close the gap, by value for effort

1. **Ellipsis, wrap and text alignment**: style ops GPUI already has; one entry each in the op
   table. (Scroll, margin and size limits were here until 2026-12-19, and are done.)
2. **Inspector controls** for share, palette, shadow and hover.
3. **More of Zed's controls**: checkbox, switch, toggle, divider, then input and menu.
4. **A view inside a view**, so a screen can be composed.
5. **Accessibility roles and labels** in the inspector.
6. **`gpui-kit` as a second kit**: 75+ controls, Apache-2.0, 1.0 since 2026-12-14. It would make
   Shitae useful outside Zeo, and puts it beside the designers that already target it.

## Sources (read 2026-12-19)

crates.io for versions, dates and licences ·
[GPUI](https://github.com/zed-industries/gpui) and
[its accessibility issues](https://github.com/zed-industries/gpui/issues/679) ·
[gpui-kit](https://github.com/longbridge/gpui-kit) ·
[Slint](https://github.com/slint-ui/slint) (README, CHANGELOG, `tools/lsp/preview`) ·
[egui](https://github.com/emilk/egui) · [iced](https://github.com/iced-rs/iced),
[#552](https://github.com/iced-rs/iced/issues/552) ·
[Dioxus](https://github.com/DioxusLabs/dioxus) · [Tauri](https://github.com/tauri-apps/tauri) ·
[Freya](https://github.com/freya-rs/freya) · [Xilem](https://github.com/linebender/xilem) ·
[Floem](https://github.com/lapce/floem) · [Vizia](https://github.com/vizia/vizia) ·
[Makepad](https://github.com/makepad/makepad) · [Relm4](https://github.com/Relm4/Relm4) ·
[CXX-Qt](https://github.com/KDAB/cxx-qt) ·
[Qt Bridge for Rust](https://github.com/qt/qtbridge-rust),
[its preview announcement](https://www.qt.io/blog/qt-bridges-technology-preview-rust-csharp) ·
[Qt platforms](https://doc.qt.io/qt-6/supported-platforms.html) and
[licences](https://doc.qt.io/qt-6/licensing.html) ·
[Flutter platforms](https://docs.flutter.dev/reference/supported-platforms) ·
[GTK 4](https://docs.gtk.org/gtk4/) ·
[Kit Designer](https://github.com/antipro/KitDesigner) · [Tailor](https://github.com/wess/tailor).

An independent hands-on survey of 2026 refuses automated readers, so input methods and screen
readers were not checked beyond each project's claim.
