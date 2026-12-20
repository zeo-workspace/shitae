#!/usr/bin/env bash
# M6 equivalence proof: Zeo's Context Usage card drawn three ways (its hand-written code,
# Shitae's canvas, the Rust shitae-gen printed) compared pixel for pixel, in every state and
# with the pointer over a row. On a private Xvfb display (never the operator's).
# Build first: ZED_TREE=<tree> bash kit-zed/build.sh.
# Pass: 0 differing pixels everywhere, and the controls (other state, hovered or not) differ.
# Output: docs/proofs/m6-equivalence/ (results.txt, harness.log, *.png).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/m6-equivalence"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:170}"
binary="${root}/kit-zed/target/debug/equivalence"
document="kit-zed/examples/context_usage.shitae"
fixtures="kit-zed/examples/context_usage.fixtures.ron"
generated="kit-zed/app/src/generated"
names=("full count" "estimated" "loading" "failed")
# A row of the card, inside a cell.
hover_x=200
hover_y=120

[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}
cargo build -q -p shitae-gen
target/debug/shitae-gen "${document}" --kit zed --check --out "${generated}/context_usage.rs" \
	--fixtures-out "${generated}/context_usage_fixtures.rs" --view-module super::context_usage
target/debug/shitae-gen kit-zed/examples/thread_row.shitae --kit zed --check --out "${generated}/thread_row.rs" \
	--fixtures-out "${generated}/thread_row_fixtures.rs" --view-module super::thread_row
[[ -x "${binary}" && "${binary}" -nt "${generated}/context_usage.rs" ]] || {
	echo "the harness is missing or older than the generated code: run kit-zed/build.sh" >&2
	exit 2
}

work="$(mktemp -d)"
pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	rm -rf "${work}"
}
trap cleanup EXIT
# -noreset: an Xvfb with no client left starts over, the pointer back in the middle.
Xvfb "${display}" -noreset -screen 0 1400x320x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1
: >"${out}/harness.log"
: >"${out}/results.txt"
failed=0

say() { echo "$1" | tee -a "${out}/results.txt"; }
# Two moves, a pixel apart: GPUI draws a hover on the frame after the move that caused it, and a
# pointer that stops dead leaves that frame undrawn (seen 2026-12-19, in all three cells).
point() {
	DISPLAY="${display}" xdotool mousemove "$1" "$2"
	sleep 0.3
	DISPLAY="${display}" xdotool mousemove "$(($1 + 1))" "$2"
	sleep 0.5
}
# crop_cell <screenshot> <cell 0..2> <file> — one cell, 5 px of margin for the card's shadow.
crop_cell() { magick "$1" -crop "450x300+$((15 + 460 * $2))+15" +repage "$3"; }
differing() { magick compare -metric AE "$1" "$2" null: 2>&1 >/dev/null | cut -d' ' -f1 || true; }
# same <label> <stem> — the canvas and the generated code against the hand-written card.
same() {
	local colors canvas code verdict="equal"
	colors="$(magick "${work}/$2-0.png" -format %k info:)"
	canvas="$(differing "${work}/$2-0.png" "${work}/$2-1.png")"
	code="$(differing "${work}/$2-0.png" "${work}/$2-2.png")"
	if [[ "${canvas}" != 0 || "${code}" != 0 ]]; then verdict="DIFFERENT"; fi
	if ((colors < 20)); then verdict="BLANK"; fi
	[[ "${verdict}" == equal ]] || failed=1
	say "$1: canvas ${canvas}, generated code ${code} pixels from the first cell, ${colors} colors -> ${verdict}"
}
# control <label> <a.png> <b.png> — the comparison must be able to fail.
control() {
	local pixels
	pixels="$(differing "$2" "$3")"
	if [[ ! "${pixels}" =~ ^[0-9.e+]+$ || "${pixels}" == 0 ]]; then
		failed=1
		say "control, $1: '${pixels}' differing pixels -> BROKEN"
	else
		say "control, $1: ${pixels} differing pixels -> the test sees differences"
	fi
}

# draw_state <example> — one example of "${document}", three times over, compared.
draw_state() {
	local name="$1" app waited cell
	stem="${name// /-}"
	log="${work}/run.log"
	# Before the window exists: Xvfb starts the pointer in the middle, on the canvas's card.
	point 700 318
	env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
		XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
		"${binary}" "${document}" "${fixtures}" "${name}" >"${log}" 2>&1 &
	app="$!"
	pids+=("${app}")
	waited=0
	until grep -qF '"event":"drawn"' "${log}"; do
		if ! kill -0 "${app}" 2>/dev/null || ((waited >= 150)); then
			cat "${log}" >&2
			exit 1
		fi
		sleep 0.1
		waited=$((waited + 1))
	done
	grep -F '"event"' "${log}" >>"${out}/harness.log"
	grep -qF '"problems":"","props":"true"' "${log}" || {
		failed=1
		say "${name}: the canvas reported problems or the props did not fit"
	}
	sleep 1.5
	DISPLAY="${display}" import -window root "${out}/${stem}.png"
	for cell in 0 1 2; do crop_cell "${out}/${stem}.png" "${cell}" "${work}/${stem}-${cell}.png"; done
	same "${name}" "${stem}"
	if [[ "${name}" == "full count" ]]; then
		for cell in 0 1 2; do
			point "$((20 + 460 * cell + hover_x))" "${hover_y}"
			DISPLAY="${display}" import -window root "${work}/hover.png"
			crop_cell "${work}/hover.png" "${cell}" "${work}/hover-${cell}.png"
		done
		cp "${work}/hover.png" "${out}/hover.png"
		same "${name}, pointer over a row" hover
		point 700 318
		DISPLAY="${display}" import -window root "${work}/left.png"
		for cell in 0 1 2; do crop_cell "${work}/left.png" "${cell}" "${work}/left-${cell}.png"; done
		same "${name}, pointer gone again" left
		[[ "$(differing "${work}/left-0.png" "${work}/${stem}-0.png")" == 0 ]] || {
			failed=1
			say "the hover stays after the pointer left"
		}
		control "hovered or not" "${work}/hover-0.png" "${work}/${stem}-0.png"
	fi
	kill "${app}"
	wait "${app}" 2>/dev/null || true
}
for name in "${names[@]}"; do draw_state "${name}"; done
control "full count or estimated" "${work}/full-count-0.png" "${work}/estimated-0.png"
# Zed's label where space runs out. Nothing here was written by hand: both outer cells are the
# generated code.
document="kit-zed/examples/thread_row.shitae"
fixtures="kit-zed/examples/thread_row.fixtures.ron"
for name in "fits" "cut" "done"; do draw_state "${name}"; done
control "short or long names" "${work}/fits-0.png" "${work}/cut-0.png"
exit "${failed}"
