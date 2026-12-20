#!/usr/bin/env bash
# `shitae-shot` proof: pictures of every state with no window and no display.
#
# Checks: every example of every design is drawn; two runs are identical; changing one example
# names that one only; the picture is what a real window shows (the interpreter's half of
# shitae-equiv, on a private Xvfb display, never the operator's); a bad color, an unknown
# example and a missing file are reported with their exit codes.
# With kit-zed built (kit-zed/build.sh), the same for Zed's controls.
# Output: docs/proofs/shot/ (results.txt, *.png).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
out="${PWD}/docs/proofs/shot"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:172}"
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}
cargo build -q -p shitae-equiv
(cd shot && cargo build -q)
work="$(mktemp -d)"
pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	rm -rf "${work}"
}
trap cleanup EXIT

failed=0
: >"${out}/results.txt"
check() { # name, command...
	local name="$1" verdict=PASS
	shift
	"$@" || {
		verdict=FAIL
		failed=1
	}
	echo "${verdict} ${name}" | tee -a "${out}/results.txt"
}
program="shot/target/debug/shitae-shot"
# No display, and nothing of this shell's environment (it can hold tokens).
shot() { env -i PATH="${PATH}" HOME="${HOME}" LANG=C.UTF-8 "${program}" "$@" 2>>"${work}/log"; }
# exits <code> <arguments...>
# shellcheck disable=SC2329 # called through check
exits() {
	local wanted="$1" got=0
	shift
	shot "$@" >"${work}/last" || got=$?
	[[ "${got}" == "${wanted}" ]]
}

for design in question_card message_list thread_list; do
	check "${design}: drawn with no display" exits 0 "examples/${design}.shitae" --out "${work}/kept"
	examples="$(grep -c '^            name: ' "examples/${design}.fixtures.ron")"
	check "${design}: one picture per example (${examples})" \
		test "$(find "${work}/kept" -name "${design}.*.png" | wc -l)" = "${examples}"
	check "${design}: a second run is identical" \
		exits 0 "examples/${design}.shitae" --compare "${work}/kept"
done

cp examples/question_card.shitae "${work}/"
sed 's/Yes, run it locally/Yes, run it here/' examples/question_card.fixtures.ron >"${work}/question_card.fixtures.ron"
check "one example changed: exit 1" \
	exits 1 "${work}/question_card.shitae" --compare "${work}/kept" --out "${work}/changed"
check "one example changed: only that one is named" \
	test "$(grep -v '"compared":"same"' "${work}/last" | grep -o '"example":"[^"]*"')" = '"example":"single option"'
check "one example changed: only that one is written" test "$(ls "${work}/changed")" = question_card.single-option.png

sed 's/Theme("text_muted")/Theme("text_mutde")/' examples/question_card.shitae >"${work}/question_card.shitae"
check "a misspelled color: exit 1" exits 1 "${work}/question_card.shitae" --out "${work}/typo"
check "a misspelled color: named" grep -q "unknown color .text_mutde." "${work}/log"
check "an unknown example: exit 2" exits 2 examples/question_card.shitae --out "${work}/x" --example nope
check "a missing design: exit 2" exits 2 "${work}/none.shitae" --out "${work}/x"

# The same example in a real window. Cut inside the card: the pictures have another color
# behind its rounded corners.
Xvfb "${display}" -screen 0 1000x700x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1
env -i PATH="${PATH}" HOME="${HOME}" LANG=C.UTF-8 DISPLAY="${display}" XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
	SHITAE_EQUIV_GRAY=1 target/debug/shitae-equiv examples/question_card.shitae examples/question_card.fixtures.ron default >"${work}/window.log" 2>&1 &
pids+=("$!")
for _ in $(seq 100); do
	grep -q '"event":"drawn"' "${work}/window.log" && break
	sleep 0.1
done
sleep 1.5
DISPLAY="${display}" import -window root "${work}/window.png"
shot examples/question_card.shitae --out "${work}/one" --example default --scale 1 >/dev/null
magick "${work}/one/question_card.default.png" -crop 384x229+24+24 +repage "${work}/b.png"
# With no window manager the window is not at 0,0: look a few pixels around.
differing=""
for x in 26 27 28 29 30; do
	for y in 26 27 28 29 30; do
		magick "${work}/window.png" -crop "384x229+${x}+${y}" +repage "${work}/a.png"
		differing="$(magick compare -metric AE "${work}/a.png" "${work}/b.png" null: 2>&1 | cut -d' ' -f1 || true)"
		[[ "${differing}" == 0 ]] && break 2
	done
done
check "the same as in a window (${differing} pixels differ)" test "${differing}" = 0
check "and the cut is not blank" test "$(magick "${work}/a.png" -format %k info:)" -gt 20

cp "${work}/kept/question_card.default.png" "${work}/kept/thread_list.long.png" "${out}/"
if [[ -x kit-zed/target/debug/shitae-shot-zed ]]; then
	program="kit-zed/target/debug/shitae-shot-zed"
	card="kit-zed/examples/context_usage.shitae"
	check "Zed's kit: Zeo's card, drawn with no display" exits 0 "${card}" --out "${work}/zed"
	check "Zed's kit: a second run is identical" exits 0 "${card}" --compare "${work}/zed"
	cp "${work}/zed/context_usage.full-count.png" "${out}/"
else
	echo "SKIP Zed's kit: not built" | tee -a "${out}/results.txt"
fi
exit "${failed}"
