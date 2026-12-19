# The start screen: proof

Run 2026-12-19 by [`scripts/start-proof.sh`](../../../scripts/start-proof.sh) with the real editor,
on a private Xvfb display and a private D-Bus. Raw output: `results.txt`, 12 of 12 pass.

| Picture | What it shows |
|---|---|
| `1-start.png` | `shitae` with no file: three starting points, Open a design, Recent |
| `2-new-design.png` | a design made from the question card template, in the editor |
| `3-recent.png` | the same design offered under Recent |
| `4-refused.png` | a name that already exists: refused, nothing overwritten |
| `5-not-a-design.png` | a file that is not a design: the start screen says why |

Not covered: the file dialog is a stand-in (`scripts/fake-portal.py`), so KDE's own dialog, the
applications menu and a Wayland window still need a look on a real desktop. The Zed kit
(`kit-zed/`) was not rebuilt with the changed launch code: it needs a Zed tree.
