#!/usr/bin/env bash
# M4 proof: drag-and-drop and bindings through the real window, on a private Xvfb display
# (never the operator's), driven by xdotool, on a temp copy of examples/question_card.shitae.
#
# Steps: save untouched (A) -> in the layers tree drag `answer` onto the strip above `skip`
# -> drag the palette's Text onto the `footer` layer -> on the canvas drag the kicker text
# onto the title -> in Bindings mode bind the title to props.options[props.selected].label
# and show it only when !props.answered -> save (B) -> undo x5, save (C).
# Pass: B has exactly that structure (read back from the file), B still generates Rust, and
# C == A byte for byte. Output: docs/proofs/m4-drag-bindings/.
# Coordinates match the 1400x900 layout of 2026-12-18; a layout change moves them.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/m4-drag-bindings"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:164}"

[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}

cargo build -q -p shitae -p shitae-gen
binary="${root}/target/debug/shitae"

work="$(mktemp -d)"
cp examples/question_card.shitae examples/question_card.fixtures.ron "${work}/"
document="${work}/question_card.shitae"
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
saves=0
save_as() {
	x key ctrl+s
	saves=$((saves + 1))
	wait_count '"event":"save"' "${saves}"
	cp "${document}" "${work}/$1"
}
# drag <x1> <y1> <x2> <y2> — press, move in steps (GPUI starts a drag only after motion), release.
drag() {
	x mousemove "$1" "$2"
	x mousedown 1
	local step
	for step in 1 2 3 4 5 6 7 8; do
		x mousemove $(($1 + ($3 - $1) * step / 8)) $(($2 + ($4 - $2) * step / 8))
		sleep 0.05
	done
	sleep 0.3
	x mouseup 1
	sleep 0.6
}

wait_count '"event":"load"' 1
sleep 2
x mousemove 700 600
save_as A

drag 60 606 70 539 # layer `answer` onto the strip above `skip`
wait_count '"event":"drop"' 1
drag 197 717 70 526 # palette Text onto the `footer` layer
wait_count '"event":"drop"' 2
shot layers-after-drops
drag 380 141 480 173 # canvas: the kicker text onto the title
wait_count '"event":"drop"' 3
shot canvas-after-drop

x mousemove 502 21 click 1 # Bindings tab
sleep 0.5
x mousemove 480 173 click 1 # the title on the canvas
sleep 0.5
x mousemove 1260 156 click 1 # Bind to: props.options[props.selected].label
sleep 0.5
x mousemove 1240 432 click 1 # Shown when: !props.answered
sleep 0.5
shot bindings
save_as B

x key --delay 100 ctrl+z ctrl+z ctrl+z ctrl+z ctrl+z
sleep 0.5
save_as C

# Read B's tree back from the file: canonical RON indents each nesting level the same way,
# so an `id:` line's indent gives its depth, and the nearest shallower id is its parent.
python3 -I - "${work}/B" >"${out}/tree-B.txt" <<'PY'
import re, sys
stack, rows = [], []
for line in open(sys.argv[1], encoding="utf-8"):
    m = re.match(r'^( *)id: "([^"]+)"', line)
    if not m:
        continue
    depth = len(m.group(1))
    while stack and stack[-1][0] >= depth:
        stack.pop()
    rows.append((m.group(2), stack[-1][1] if stack else "-"))
    stack.append((depth, m.group(2)))
for node, parent in rows:
    print(f"{parent} > {node}")
PY
gen_ok="no"
target/debug/shitae-gen "${work}/B" --out "${work}/B.rs" 2>>"${out}/app.log" && gen_ok="yes"
# The title's own fields: the lines at its `id:` indent, up to the end of the node.
title_block="$(awk '
	/id: "qc-title"/ { match($0, /^ */); n = RLENGTH; on = 1 }
	on { match($0, /^ */); if (RLENGTH < n) exit; if (RLENGTH == n) print }
' "${work}/B")"
check() { grep -qxF -- "$1" "${out}/tree-B.txt" && echo yes || echo NO; }
order() {
	local a b
	a="$(grep -nxF -- "$1" "${out}/tree-B.txt" | cut -d: -f1)"
	b="$(grep -nxF -- "$2" "${out}/tree-B.txt" | cut -d: -f1)"
	[[ -n "${a}" && -n "${b}" && "${a}" -lt "${b}" ]] && echo yes || echo NO
}
{
	echo "drops logged: $(grep -c '"event":"drop"' "${out}/app.log")"
	echo "answer now before skip in the footer: $(order 'qc-footer > qc-answer-button' 'qc-footer > qc-skip')"
	echo "palette Text inserted inside the footer: $(check 'qc-footer > text-1')"
	echo "kicker moved from the header to the root, after the title: $(check 'qc-root > qc-kicker') / $(order 'qc-root > qc-title' 'qc-root > qc-kicker')"
	grep -qF 'Bind("props.options[props.selected].label")' <<<"${title_block}" && b=yes || b=NO
	echo "title bound to props.options[props.selected].label: ${b}"
	grep -qF 'when: Some("!props.answered")' <<<"${title_block}" && w=yes || w=NO
	echo "title shown when !props.answered: ${w}"
	echo "the edited document still generates Rust: ${gen_ok}"
	cmp -s "${work}/A" "${work}/C" && echo "C == A after undo x5: yes" || echo "C == A after undo x5: NO"
	kill -0 "${app_pid}" 2>/dev/null && echo "app alive at the end: yes" || echo "app alive at the end: NO"
} | tee "${out}/results.txt"
diff -u "${work}/A" "${work}/B" | sed "s|${work}/||" >"${out}/edits.diff" || true
grep -q 'NO' "${out}/results.txt" && exit 1
exit 0
