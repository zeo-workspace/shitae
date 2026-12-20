#!/usr/bin/env bash
# Typing plain words in a bound text field, and the Margin/Limits/Scroll controls, in the
# real editor on a private Xvfb display (never the operator's). Works on copies.
#
# 1. Bind the `Skip` label (the switch quotes it), then type words without quotes: they must
#    become text, with no edit refused (the operator's first test, 2026-12-19).
# 2. On a scrolled list, the selection outline stays on the visible part; then Margin, Max
#    height and Scroll each write their op.
# Output: docs/proofs/typed-text/. Coordinates match the 1400x900 layout of 2026-12-19.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/typed-text"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:171}"
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}
cargo build -q -p shitae

work="$(mktemp -d)"
cp examples/*.shitae examples/*.fixtures.ron "${work}/"
pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	rm -rf "${work}"
}
trap cleanup EXIT
Xvfb "${display}" -screen 0 1400x900x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1

x() {
	DISPLAY="${display}" xdotool "$@"
	sleep 0.4
}
shot() { DISPLAY="${display}" import -window root "${out}/$1.png"; }
open() {
	env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
		XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" XDG_STATE_HOME="${work}/state" \
		target/debug/shitae "${work}/$1.shitae" >"${out}/$1.log" 2>&1 &
	app="$!"
	pids+=("${app}")
	sleep 3
}
failed=0
check() {
	local what="$1"
	shift
	if "$@"; then echo "${what}: yes"; else
		echo "${what}: NO"
		failed=1
	fi
}

open question_card
x mousemove 80 576 click 1   # layer `label` of `skip`
x mousemove 1304 123 click 1 # bind
shot bound
x key ctrl+s
cp "${work}/question_card.shitae" "${work}/bound"
x mousemove 1198 123 click 1 # the field
x key --delay 20 BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace
x type --delay 20 "Not now, thanks"
x key Return
shot words
x key ctrl+s
kill "${app}"
wait "${app}" 2>/dev/null || true
check "bind keeps the word, quoted" grep -qF 'Text(Bind("\"Skip\""))' "${work}/bound"
check "words become text" grep -qF 'Text(Literal("Not now, thanks"))' "${work}/question_card.shitae"
# shellcheck disable=SC2329 # called through check
refused() { ! grep -q edit_refused "${out}/question_card.log"; }
check "no edit refused" refused

open message_list
x mousemove 384 63 click 1 # fixture `scrolls`
x mousemove 65 140 click 1 # layer `messages`
shot outline
x mousemove 480 220 click --repeat 2 5 # wheel over the list
shot outline-scrolled
outline() { magick "${out}/$1.png" -crop 385x8+302+"$2" +repage -fill black +opaque '#6b9bf2' -format '%[fx:mean>0]' info:; }
for image in outline outline-scrolled; do
	for edge in 156 306; do
		on="$(outline "${image}" "${edge}")"
		check "${image}: outline at y ${edge}" test "${on}" = 1
	done
done
# The inspector to its end, then up to the Margin and Limits sections.
x mousemove 1250 600 click --repeat 40 --delay 15 5
x click --repeat 5 --delay 30 4
x mousemove 1224 478 click 1 # Margin ›
x mousemove 1309 716 click 1 # Max height ›
x mousemove 1218 749 click 1 # Scroll: Horizontal too
shot limits
x key ctrl+s
kill "${app}"
wait "${app}" 2>/dev/null || true
# Counted against the example: other nodes of it already have some of these ops.
count() { { grep -oE -- "$1" "$2" || true; } | wc -l; }
for op in '\bM\(' 'MaxH\(Px\(158' 'ScrollX'; do
	before="$(count "${op}" examples/message_list.shitae)"
	after="$(count "${op}" "${work}/message_list.shitae")"
	check "saved one more ${op}" test "${after}" = "$((before + 1))"
done
exit "${failed}"
