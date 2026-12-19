# M6: Zeo's Context Usage card, pixel for pixel — proof

Run 2026-12-19 by [`scripts/kit-zed-equivalence.sh`](../../../scripts/kit-zed-equivalence.sh) on
a private Xvfb display, built on Zeo 0.64.0's tree (Zed `82c2690b`), theme One Dark.

Each screenshot holds the same card three times, left to right:

1. **Zeo's own**: the drawing code of `context_usage_card.rs`, copied by hand into
   [`original_context_usage.rs`](../../../kit-zed/app/src/original_context_usage.rs);
2. **the canvas**: [`context_usage.shitae`](../../../kit-zed/examples/context_usage.shitae) drawn
   by the interpreter;
3. **the generated Rust**: what `shitae-gen --kit zed` prints from that document
   ([`context_usage.rs`](../../../kit-zed/app/src/generated/context_usage.rs)).

**Result: 0 differing pixels** against Zeo's own, for both, in all four states, with the pointer
over a row, and after it leaves ([`results.txt`](results.txt)). Two controls (another state;
hovered or not) do differ, so the comparison can see a difference.

The generated file uses Zed's controls directly and nothing of Shitae's, so a Zeo patch carrying
it adds no dependency.

## Found on the way

A hover without an element id sticks, or never shows: GPUI keeps hover state by id. The canvas
and the generator now give every hovering node an id, with its position when it repeats; a hover
on the root is refused, since the caller owns the root's id.

## Not covered

- The card inside Zeo: its outer wrapper, data and clicks. That is the Zeo patch's proof: hub
  `docs/assets/zeo-0460-context-card-generated-2026-12-19`.
- The tooltips, and any theme but One Dark.
- The reference is a copy: if Zeo's card changes, this proof does not notice.
