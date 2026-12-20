#!/usr/bin/env bash
# M3 proof: for every fixture of examples/question_card.shitae, the interpreter (left) and
# the generated code (right) are drawn by crates/shitae-equiv on a private Xvfb display
# (never the operator's), and the two halves must match pixel for pixel. Then the same for
# the M5 example (examples/question-card-project/), whose option rows are a Rust component:
# the interpreter calls it through a registry, the generated code calls it directly. Last,
# examples/message_list.shitae (margins, limits, scrolling), at rest and after the wheel.
#
# Guards against a vacuous pass: each half must hold a drawing (many colors, not a blank
# cell), and two different fixtures must NOT match (the comparison can see a difference).
# Output: docs/proofs/m3-equivalence/ (per-fixture PNGs, results.txt, harness.log).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/m3-equivalence"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:163}"
document="examples/question_card.shitae"
fixtures="examples/question_card.fixtures.ron"
project="examples/question-card-project"
names=("default" "hovered" "keyboard focus" "long title" "single option" "answered")

[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}

# The checked-in generated code must be what the document generates today.
cargo build -q -p shitae-gen -p shitae-equiv
target/debug/shitae-gen "${document}" --check \
	--out crates/shitae-equiv/src/generated/question_card.rs \
	--fixtures-out crates/shitae-equiv/src/generated/question_card_fixtures.rs \
	--view-module super::question_card
target/debug/shitae-gen "${project}/question_card.shitae" --check \
	--components "${project}/components" \
	--out crates/shitae-equiv/src/generated/question_card_project.rs \
	--fixtures-out crates/shitae-equiv/src/generated/question_card_project_fixtures.rs \
	--view-module super::question_card_project
target/debug/shitae-gen examples/message_list.shitae --check \
	--out crates/shitae-equiv/src/generated/message_list.rs \
	--fixtures-out crates/shitae-equiv/src/generated/message_list_fixtures.rs \
	--view-module super::message_list
target/debug/shitae-gen examples/thread_list.shitae --check \
	--out crates/shitae-equiv/src/generated/thread_list.rs \
	--fixtures-out crates/shitae-equiv/src/generated/thread_list_fixtures.rs \
	--view-module super::thread_list

work="$(mktemp -d)"
pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	rm -rf "${work}"
}
trap cleanup EXIT

Xvfb "${display}" -screen 0 1000x700x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1
: >"${out}/harness.log"
: >"${out}/results.txt"
failed=0

# scroll_both — the same wheel steps over the list and the tags of each half.
wheel=""
scroll_both() {
	local left
	for left in 35 535; do
		DISPLAY="${display}" xdotool mousemove "$((left + 100))" 120 click --repeat 2 5
		DISPLAY="${display}" xdotool mousemove "$((left + 100))" 238 click --repeat 2 7
	done
	DISPLAY="${display}" xdotool mousemove 990 690
	sleep 0.5
}

# shot <fixture> <file stem> [--components] — draw one fixture of "${document}", screenshot,
# cut out the two cells. The crop
# stays inside the cells: without a window manager GPUI draws its own window edge, which
# differs between the left and right halves of the window and is not the design.
shot() {
	local name="$1" stem="$2" log="${work}/run.log"
	local mode=("${@:3}")
	env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
		XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
		target/debug/shitae-equiv "${mode[@]}" "${document}" "${fixtures}" "${name}" >"${log}" 2>&1 &
	local app="$!" waited=0
	until grep -qF '"event":"drawn"' "${log}"; do
		kill -0 "${app}" 2>/dev/null || {
			cat "${log}" >&2
			return 1
		}
		((waited >= 300)) && return 1
		sleep 0.1
		waited=$((waited + 1))
	done
	sleep 1.5
	[[ -z "${wheel}" ]] || scroll_both
	DISPLAY="${display}" import -window root "${out}/${stem}.png"
	kill "${app}"
	wait "${app}" 2>/dev/null || true
	grep -F '"event"' "${log}" >>"${out}/harness.log"
	grep -qF '"problems":"0","adapter":"true"' "${log}" || {
		echo "${name}: the interpreter reported problems or the adapter failed" >&2
		return 1
	}
	magick "${out}/${stem}.png" -crop 470x660+15+15 +repage "${work}/${stem}-left.png"
	magick "${out}/${stem}.png" -crop 470x660+515+15 +repage "${work}/${stem}-right.png"
}

# differing <a.png> <b.png> — how many pixels differ.
differing() {
	magick compare -metric AE "$1" "$2" null: 2>&1 >/dev/null | cut -d' ' -f1 || true
}

# suite <stem prefix> <label prefix> [--components] — every fixture, then the control.
suite() {
	local prefix="$1" label="$2" mode=("${@:3}") name stem colors diff_px verdict control
	for name in "${names[@]}"; do
		stem="${prefix}${name// /-}"
		shot "${name}" "${stem}" "${mode[@]}"
		colors="$(magick "${work}/${stem}-left.png" -format %k info:)"
		diff_px="$(differing "${work}/${stem}-left.png" "${work}/${stem}-right.png")"
		verdict="equal"
		if [[ "${diff_px}" != "0" ]]; then
			verdict="DIFFERENT"
			failed=1
			magick compare "${work}/${stem}-left.png" "${work}/${stem}-right.png" "${out}/${stem}-diff.png" 2>/dev/null || true
		fi
		if ((colors < 20)); then
			verdict="BLANK"
			failed=1
		fi
		echo "${label}${name}: ${diff_px} differing pixels, ${colors} colors in the drawing -> ${verdict}" | tee -a "${out}/results.txt"
	done

	# The comparison must be able to fail: two fixtures that differ must not compare equal.
	control="$(differing "${work}/${prefix}${names[0]}-left.png" "${work}/${prefix}${names[1]}-left.png")"
	if [[ "${control}" == "0" ]]; then
		echo "${label}control (${names[0]} vs ${names[1]}): 0 differing pixels -> BROKEN, the test cannot see a difference" | tee -a "${out}/results.txt"
		failed=1
	else
		echo "${label}control (${names[0]} vs ${names[1]}): ${control} differing pixels -> the test sees differences" | tee -a "${out}/results.txt"
	fi
}

suite "" ""
document="${project}/question_card.shitae"
fixtures="${project}/question_card.fixtures.ron"
suite "component-" "component " --components

document="examples/message_list.shitae"
fixtures="examples/message_list.fixtures.ron"
names=("fits" "scrolls" "compact")
suite "messages-" "messages " --messages

document="examples/thread_list.shitae"
fixtures="examples/thread_list.fixtures.ron"
names=("short" "long")
suite "threads-" "threads " --threads

document="examples/message_list.shitae"
fixtures="examples/message_list.fixtures.ron"
wheel="yes"
names=("scrolls" "compact")
suite "messages-wheel-" "messages after the wheel " --messages
for name in "${names[@]}"; do
	moved="$(differing "${work}/messages-${name}-left.png" "${work}/messages-wheel-${name}-left.png")"
	if [[ "${moved}" == "0" ]]; then
		echo "messages ${name}: the wheel moved nothing -> BROKEN" | tee -a "${out}/results.txt"
		failed=1
	else
		echo "messages ${name}: the wheel moved ${moved} pixels" | tee -a "${out}/results.txt"
	fi
done
exit "${failed}"
