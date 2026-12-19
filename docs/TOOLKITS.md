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

## Visual designers

| | Shitae | Qt Designer / Design Studio | Slint live preview | Cambalache (GTK) | Kit Designer (GPUI) | Tailor (GPUI) |
|---|---|---|---|---|---|---|
| Draws the toolkit's own controls | Zed's 4, or plain GPUI | all | all | all | 99 of `gpui-kit` | `guise`'s |
| Drag and drop, undo | yes | yes | yes | yes | yes | yes |
| Output | Rust, one way | C++/Python class, or QML | edits the `.slint` file | XML loaded at run time | XML loaded at run time | Rust, or a whole crate |
| All states side by side, from sample data | **yes** | a states view in Design Studio | editable sample data | — | — | — |
| Canvas proven equal to the output | **pixel test** | same engine | same engine | same engine | same engine | same components |
| Your own components drawn live | yes, Rust, hot-patched | plugin | yes, `.slint` | — | — | — |
| Event logic | handler names only | signals and slots | in `.slint` | signal names | handler names | written in the tool |
| Animation | no | yes | in code | — | — | — |
| Runs on | Linux | desktop | desktop, browser | Linux | desktop | macOS releases |
| Age | days | decades | years | years | weeks | months |

## What Shitae can do today, and where it stops

| Area | Now | Limit |
|---|---|---|
| Layout | row, column, gap, padding, width and height, grow, align, justify | no margin, grid, scroll, wrap, absolute position, minimum or maximum size |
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

1. **Scroll, margin, minimum and maximum size, ellipsis**: style ops GPUI already has; one entry
   each in the op table.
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
