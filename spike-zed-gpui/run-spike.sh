#!/usr/bin/env bash
# Can Shitae be built on a Zed tree's GPUI and draw Zed's own `ui` components?
# Usage: ZED_TREE=<a Zed or Zeo source tree with gpui/ inside> bash run-spike.sh
# Reads the tree, never writes to it. Draws on a private Xvfb display.
# Output: evidence/ (build.log, tree.txt, app.log, editor.png).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${here}"
: "${ZED_TREE:?set ZED_TREE to a Zed or Zeo source tree}"
display="${PROOF_DISPLAY:-:91}"
[[ -d "${ZED_TREE}/gpui/crates/gpui" ]] || {
	echo "${ZED_TREE} has no gpui/crates/gpui" >&2
	exit 2
}
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}
mkdir -p evidence
for file in Cargo.toml app/Cargo.toml; do
	sed "s|@ZED@|${ZED_TREE}|g" "${file}.in" >"${file}"
done
# The tree's own lock, so the shared dependencies are the versions Zed builds with.
[[ -f Cargo.lock ]] || cp "${ZED_TREE}/Cargo.lock" Cargo.lock

if ! cargo build 2>&1 | tee evidence/build.log | tail -3; then
	grep -nE '^error' evidence/build.log | head -20 >&2
	exit 1
fi
# The log is committed: no machine paths in it.
sed -i "s|${ZED_TREE}|\$ZED_TREE|g;s|${here%/*}|shitae|g" evidence/build.log
# One gpui in the graph is the whole point: two would mean two `AnyElement` types.
cargo tree -i gpui --depth 1 | sed "s|${ZED_TREE}|\$ZED_TREE|g;s|${here%/*}|shitae|g" >evidence/tree.txt

pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() { for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done; }
trap cleanup EXIT
Xvfb "${display}" -screen 0 1400x900x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1
env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
	XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
	target/debug/spike-zed-gpui card.shitae >evidence/app.log 2>&1 &
app="$!"
pids+=("${app}")
waited=0
until grep -q zed_theme_ready evidence/app.log; do
	kill -0 "${app}" 2>/dev/null || {
		cat evidence/app.log >&2
		exit 1
	}
	((waited >= 200)) && {
		echo "no Zed component was drawn" >&2
		exit 1
	}
	sleep 0.1
	waited=$((waited + 1))
done
sleep 2
DISPLAY="${display}" import -window root evidence/editor.png
kill -0 "${app}" && echo "drawn; app alive"
grep -c component_failed evidence/app.log || true
