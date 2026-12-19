#!/usr/bin/env bash
# M2 proof: the editor changes a document through its inspector and saves it, on a private
# Xvfb display (never the operator's), driven by xdotool. Works on a copy of
# examples/question_card.shitae in a temp dir, so the hand-written example is never touched.
#
# Steps: save untouched (A, the canonical form) -> select the `options` layer, step its gap,
# cycle its background, rename it, save (B) -> undo x3, save (C) -> redo x3, save (D).
# Pass: C == A and D == B byte for byte, B differs from A in exactly those three fields, and
# every comment of the example (one added inside the edited layer included) is in A and in B.
# Output: docs/proofs/m2-editor/ (app.log, edits.diff, results.txt, *.png).
# The click coordinates match the 1400x900 layout of 2026-12-19; a layout change moves them.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/m2-editor"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:162}"

[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}

cargo build -q -p shitae
binary="${root}/target/debug/shitae"

work="$(mktemp -d)"
cp examples/question_card.shitae examples/question_card.fixtures.ron "${work}/"
document="${work}/question_card.shitae"
# A comment on the very layer the steps edit and rename.
sed -i 's|^\( *\)id: "qc-options",$|\1// PROOF: the rows.\n&|' "${document}"
grep -oE '//.*' "${document}" >"${work}/comments"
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

# wait_count <pattern> <count> — poll the log until the pattern appears <count> times.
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

wait_count '"event":"load"' 1
sleep 2
x mousemove 700 600
save_as A

x mousemove 60 277 click 1 # layer `options`
sleep 0.5
x mousemove 1223 550 click 1 # Gap ›
sleep 0.3
x mousemove 1223 868 click 1 # Background ›
sleep 0.3
x mousemove 1198 90 click 1 # Name field
sleep 0.3
x key --delay 30 BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace
x type --delay 30 choices
x key Return
sleep 0.5
shot edited
save_as B

x key --delay 100 ctrl+z ctrl+z ctrl+z
sleep 0.5
shot undone
save_as C
x key --delay 100 ctrl+shift+z ctrl+shift+z ctrl+shift+z
sleep 0.5
save_as D

# The inspector scrolls: wheel down over it and show the Text section.
x mousemove 1200 600 click --repeat 10 5
sleep 0.5
shot inspector-scrolled
x mousemove 430 21 click 1 # States tab
sleep 1
shot states-after-redo

diff -u "${work}/A" "${work}/B" | sed "s|${work}/||" >"${out}/edits.diff" || true
{
	echo "A = first save, untouched: $(wc -c <"${work}/A") bytes"
	cmp -s "${work}/A" "${work}/C" && echo "C == A after undo x3: yes" || echo "C == A after undo x3: NO"
	cmp -s "${work}/B" "${work}/D" && echo "D == B after redo x3: yes" || echo "D == B after redo x3: NO"
	echo "lines changed A -> B: $(grep -c '^[-+] ' "${out}/edits.diff")"
	# The three edits, on the `options` layer: guards against a click landing elsewhere.
	for edit in '+                name: "choices",' '+                    Gap(S1p5),' '+                    Bg(Theme("element_hover")),'; do
		shown="$(sed -E 's/^\+ +//' <<<"${edit}")"
		grep -qxF -- "${edit}" "${out}/edits.diff" && echo "edit ${shown} yes" || echo "edit ${shown} NO"
	done
	for saved in A B; do
		grep -oE '//.*' "${work}/${saved}" | cmp -s - "${work}/comments" &&
			echo "all $(wc -l <"${work}/comments") comment lines kept in ${saved}: yes" ||
			echo "all comment lines kept in ${saved}: NO"
	done
	kill -0 "${app_pid}" 2>/dev/null && echo "app alive at the end: yes" || echo "app alive at the end: NO"
} | tee "${out}/results.txt"
grep -q 'NO$' "${out}/results.txt" && exit 1
exit 0
