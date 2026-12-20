# Pictures with no window: proof

Run 2026-12-20 by [`scripts/shot-proof.sh`](../../../scripts/shot-proof.sh). Raw output: `results.txt`.

`shitae-shot` draws every example of a design to a PNG, with no display. Zed's theme, fonts, icons and controls draw the same way
(`context_usage.full-count.png`, Zeo's card).

- Two runs are identical, and a change in one example names that example alone.
- The picture is what a real window shows: 0 pixels differ inside the question card,
  with the window's text smoothed in gray, as pictures do. On a real screen a window may smooth
  text with color fringes: shapes and positions are the same, the edges of letters are not.
- A misspelled color, an unknown example and a missing file each say what is wrong.

Seen on the way: the GPUI in Zed's tree calls itself 0.3.0 too, but returns pictures in another
format. The kit turns on the `bgra-pictures` feature for it.

Not covered: another machine (fonts and graphics driver change the pixels), macOS and Windows.
