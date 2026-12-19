#!/usr/bin/env bash
# Builds Shitae with Zed's design system on a Zed or Zeo source tree.
# Usage: ZED_TREE=<tree with gpui/ inside> bash kit-zed/build.sh
# Then: kit-zed/target/debug/shitae-kit-zed <view.shitae>. Reads the tree, never writes to it.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${here}"
: "${ZED_TREE:?set ZED_TREE to a Zed or Zeo source tree}"
[[ -d "${ZED_TREE}/gpui/crates/gpui" ]] || {
	echo "${ZED_TREE} has no gpui/crates/gpui" >&2
	exit 2
}
for file in Cargo.toml app/Cargo.toml; do
	sed "s|@ZED@|${ZED_TREE}|g" "${file}.in" >"${file}"
done
# The tree patches crates of its own (tree-sitter-language...); without them it does not compile.
patches="$(awk '/^\[/ { inside = ($0 == "[patch.crates-io]"); next } inside && /^[a-z]/' "${ZED_TREE}/Cargo.toml")"
if grep -qE 'path *=|^gpui' <<<"${patches}"; then
	echo "the tree's [patch.crates-io] now has paths or gpui of its own: adapt this script" >&2
	exit 1
fi
awk -v patches="${patches}" '/^@ZED_PATCHES@$/ { print patches; next } { print }' Cargo.toml >Cargo.toml.new
mv Cargo.toml.new Cargo.toml
# The tree's own lock, so the shared dependencies are the versions Zed builds with.
[[ -f Cargo.lock ]] || cp "${ZED_TREE}/Cargo.lock" Cargo.lock
cargo build
# Two GPUIs would mean two `AnyElement` types; cargo only warns when the patch stops matching.
gpuis="$(cargo tree --prefix none --no-dedupe 2>/dev/null | grep -E '^gpui v' | sort -u)"
[[ "$(wc -l <<<"${gpuis}")" == 1 && "${gpuis}" == *"${ZED_TREE}"* ]] || {
	echo "expected the tree's gpui and no other, got: ${gpuis}" >&2
	exit 1
}
