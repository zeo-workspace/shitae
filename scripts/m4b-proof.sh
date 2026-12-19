#!/usr/bin/env bash
# M4 gap proof: variants, props and the canvas drop mark through the real window, on a
# private Xvfb display (never the operator's), driven by xdotool, on a temp copy of
# examples/question_card.shitae and its fixtures.
#
# Steps: save untouched (A) -> Design: select the title, "+ variant", set the variant's
# Background -> Bindings: "+ text", rename prop_1 to subtitle, bind the title to
# props.subtitle -> drag the kicker over the footer (mark counted), on past the card and
# release on empty canvas (no drop) -> save (B) -> undo x5, save (C).
# Pass: B has the variant, the prop and the binding (read back from the file), every fixture
# gained `subtitle`, the mark shows during the drag and is gone after the release, and C == A
# byte for byte, fixtures included. Output: docs/proofs/m4b-gaps/.
# Coordinates match the 1400x900 layout of 2026-12-19; a layout change moves them.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/m4b-gaps"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:165}"

[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}

cargo build -q -p shitae -p shitae-gen
binary="${root}/target/debug/shitae"

work="$(mktemp -d)"
cp examples/question_card.shitae examples/question_card.fixtures.ron "${work}/"
document="${work}/question_card.shitae"
fixtures="${work}/question_card.fixtures.ron"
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

# The app gets an allowlisted environment, never this shell's (which can hold tokens).
env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
	XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" XDG_STATE_HOME="${work}/state" \
	"${binary}" "${document}" >"${out}/app.log" 2>&1 &
pids+=("$!")
app_pid="$!"

wait_count() {
	local pattern="$1" count="$2" waited=0
	until (($(grep -cF -- "${pattern}" "${out}/app.log") >= count)); do
		kill -0 "${app_pid}" 2>/dev/null || {
			echo "the app exited; see ${out}/app.log" >&2
			return 1
		}
		((waited >= 100)) && {
			echo "timed out waiting for ${count}x ${pattern}" >&2
			return 1
		}
		sleep 0.1
		waited=$((waited + 1))
	done
}
x() { DISPLAY="${display}" xdotool "$@"; }
shot() { DISPLAY="${display}" import -window root "${out}/$1.png"; }
click() {
	x mousemove "$1" "$2" click 1
	sleep 0.5
}
saves=0
save_as() {
	x key ctrl+s
	saves=$((saves + 1))
	wait_count '"event":"save"' "${saves}"
	cp "${document}" "${work}/$1"
	cp "${fixtures}" "${work}/$1.fixtures"
}
# Pixels of the drop mark's colour (PENCIL, #6B9BF2) in the band holding the footer.
mark_pixels() {
	magick "${out}/$1.png" -crop 400x30+300+315 -format '%c' histogram:info:- |
		awk 'tolower($0) ~ /#6b9bf2/ { n += $1 } END { print n + 0 }'
}

wait_count '"event":"load"' 1
sleep 2
x mousemove 700 600
save_as A

click 60 252   # Design: the title layer
click 1340 341 # Style of: + variant (condition: the first one that type-checks)
click 1223 759 # Background, next value, on the new variant
shot variant

click 502 21  # Bindings tab
click 121 286 # New prop: + text -> prop_1
click 31 283  # prop_1's name, to rename it
x key --delay 30 BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace
x type --delay 30 subtitle
x key Return
sleep 0.5
click 1321 243 # Bind to: props.subtitle
shot props

shot before-drag
x mousemove 380 141 # the kicker on the canvas
x mousedown 1
for step in 1 2 3 4 5 6 7 8; do
	x mousemove $((380 + 40 * step / 8)) $((141 + 194 * step / 8))
	sleep 0.05
done
sleep 0.4
shot during-drag # over the footer
for step in 1 2 3 4 5; do
	x mousemove 420 $((335 + 27 * step))
	sleep 0.05
done
sleep 0.3
x mouseup 1 # on empty canvas: no node takes the drop
sleep 0.5
shot after-release
save_as B

x key --delay 100 ctrl+z ctrl+z ctrl+z ctrl+z ctrl+z
sleep 0.5
save_as C

gen_ok="no"
target/debug/shitae-gen "${work}/B" --out "${work}/B.rs" 2>>"${out}/app.log" && gen_ok="yes"
# The title node, nested lines included, up to the end of the node.
title_node="$(awk '
	/id: "qc-title"/ { match($0, /^ */); n = RLENGTH; on = 1 }
	on { match($0, /^ */); if (RLENGTH < n) exit; print }
' "${work}/B")"
# Layout-blind: the saved file spreads a short list over lines and ends items with commas.
flat() { tr -d ' \n' <<<"$1" | sed -E 's/,([])])/\1/g'; }
has() { grep -qF -- "$(flat "$1")" <<<"$(flat "$2")" && echo yes || echo NO; }
before="$(mark_pixels before-drag)"
during="$(mark_pixels during-drag)"
after="$(mark_pixels after-release)"
{
	echo "new variant on the title, with a Background: $(has '(when: "props.options[props.selected].recommended", style: [Bg(' "${title_node}")"
	echo "the old variant untouched: $(has '(when: "props.answered", style: [TextColor(Theme("text_muted"))])' "${title_node}")"
	echo "prop subtitle declared as text: $(has '(name: "subtitle", ty: Text)' "$(cat "${work}/B")")"
	echo "title bound to props.subtitle: $(has 'kind: Text(Bind("props.subtitle"))' "${title_node}")"
	n="$(grep -cF '"subtitle": ""' "${work}/B.fixtures" || true)"
	[[ "${n}" == 6 ]] && f=yes || f=NO
	echo "every fixture gained subtitle (6): ${f} (${n})"
	echo "the edited document still generates Rust: ${gen_ok}"
	echo "mark pixels before / during / after the drag: ${before} / ${during} / ${after}"
	((before == 0 && during > 100 && after == 0)) && m=yes || m=NO
	echo "the mark shows only during the drag: ${m}"
	d="$(grep -c '"event":"drop"' "${out}/app.log" || true)"
	[[ "${d}" == 0 ]] && d=yes || d="NO (${d})"
	echo "release on empty canvas dropped nothing: ${d}"
	cmp -s "${work}/A" "${work}/C" && echo "C == A after undo x5: yes" || echo "C == A after undo x5: NO"
	cmp -s "${work}/A.fixtures" "${work}/C.fixtures" && echo "fixtures C == A, comment kept: yes" ||
		echo "fixtures C == A, comment kept: NO"
	kill -0 "${app_pid}" 2>/dev/null && echo "app alive at the end: yes" || echo "app alive at the end: NO"
} | tee "${out}/results.txt"
{
	diff -u "${work}/A" "${work}/B" || true
	diff -u "${work}/A.fixtures" "${work}/B.fixtures" || true
} | sed "s|${work}/||" >"${out}/edits.diff"
grep -q 'NO' "${out}/results.txt" && exit 1
exit 0
