#!/usr/bin/env bash
# Recovery proof: edits survive an editor that dies. On a private Xvfb display (never the
# operator's) with a copy of examples/question-card-project, whose `option_row` is changed to
# panic while a flag file exists.
#
# Steps: edit, then kill -9 -> restart: the edits are offered, the file is untouched, an edit
# is refused -> Restore, save: the edit is in the file, the kept copy is gone -> edit, kill,
# change the file from outside, restart: the offer says so -> Discard: the file stays as it is
# -> a component panics while an edit is drawn: the process ends, that edit is offered.
# Output: docs/proofs/recovery/ (app-N.log, results.txt, *.png).
# The click coordinates match the 1400x900 layout of 2026-12-19; a layout change moves them.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/recovery"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:168}"
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}

example="${root}/examples/question-card-project"
work="$(mktemp -d)"
pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	rm -rf "${work}"
}
trap cleanup EXIT

cp -R "${example}/Cargo.toml" "${example}/Cargo.lock" "${example}/components" \
	"${example}/question_card.shitae" "${example}/question_card.fixtures.ron" "${work}/"
# The copy is elsewhere, so the relative path to shitae-component no longer resolves.
sed -i "s|path = \"\.\./\.\./\.\./crates/|path = \"${root}/crates/|" "${work}/components/Cargo.toml"
flag="${work}/panic-now"
sed -i "s|^    let radio = div()$|    if std::path::Path::new(\"${flag}\").exists() { panic!(\"PROOF: a component panics\"); }\n&|" \
	"${work}/components/src/option_row.rs"
grep -q 'PROOF: a component panics' "${work}/components/src/option_row.rs"
document="${work}/question_card.shitae"
kept="${work}/state/shitae/recovery"

cargo build -q -p shitae-launch -p shitae
program="${root}/target/recovery-launcher/debug/shitae-launcher"
target/debug/shitae-launch --write-only "${work}/components" "${document}" \
	"${work}/question_card.fixtures.ron" >/dev/null 2>&1
(cd "${work}" && CARGO_TARGET_DIR="${root}/target/recovery-launcher" cargo build -q)

Xvfb "${display}" -screen 0 1400x900x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1

runs=0
log=""
app=""
# An allowlisted environment, never this shell's (which can hold tokens).
start_app() {
	runs=$((runs + 1))
	log="${out}/app-${runs}.log"
	env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
		XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" XDG_STATE_HOME="${work}/state" \
		"${program}" "${document}" >"${log}" 2>&1 &
	app="$!"
	pids+=("${app}")
	wait_log '"event":"load"'
	sleep 1.5
}
wait_log() {
	local waited=0
	until grep -qF -- "$1" "${log}" 2>/dev/null; do
		((waited >= 100)) && {
			echo "timed out waiting for $1; see ${log}" >&2
			return 1
		}
		sleep 0.1
		waited=$((waited + 1))
	done
}
kill_app() {
	kill -9 "${app}"
	wait "${app}" 2>/dev/null || true
}
click() {
	DISPLAY="${display}" xdotool mousemove "$1" "$2" click 1
	sleep 0.4
}
shot() { DISPLAY="${display}" import -window root "${out}/$1.png"; }
kept_files() { find "${kept}" -name '*.ron' 2>/dev/null | wc -l; }
sum() { sha256sum <"${document}"; }
check() {
	local what="$1"
	shift
	if "$@"; then echo "${what}: yes"; else echo "${what}: NO"; fi
}
gap_next=(1223 377)
restore=(43 59)
discard=(111 59)
gap_under_banner=(1223 411)

{
	original="$(sum)"
	start_app
	click "${gap_next[@]}"
	check "an unsaved edit is kept outside the project" test "$(kept_files)" = 1
	kill_app
	check "the document is untouched after kill -9" test "$(sum)" = "${original}"

	start_app
	shot offered
	check "the next start offers the edits" grep -q recovery_found "${log}"
	before="$(cat "${kept}"/*.ron)"
	click "${gap_under_banner[@]}"
	DISPLAY="${display}" xdotool key ctrl+z
	sleep 0.3
	shot edit-refused
	check "an edit while offered does not overwrite them" test "$(cat "${kept}"/*.ron)" = "${before}"
	click "${restore[@]}"
	check "Restore puts them back" grep -q recovery_restored "${log}"
	shot restored
	DISPLAY="${display}" xdotool key ctrl+s
	wait_log '"event":"save"'
	check "saved: the document changed" test "$(sum)" != "${original}"
	check "saved: nothing is kept any more" test "$(kept_files)" = 0

	click "${gap_next[@]}"
	kill_app
	sed -i 's|name: "question_card"|name: "outside_edit"|' "${document}"
	outside="$(sum)"
	start_app
	shot offered-outdated
	click "${discard[@]}"
	check "Discard drops them" grep -q recovery_discarded "${log}"
	check "nothing is kept after Discard" test "$(kept_files)" = 0
	check "the outside change stays" test "$(sum)" = "${outside}"

	touch "${flag}"
	click "${gap_next[@]}"
	sleep 1
	check "a component panic ends the editor" grep -q 'PROOF: a component panics' "${log}"
	check "the process is gone" bash -c "! kill -0 ${app} 2>/dev/null"
	check "the edit that led to it is kept" test "$(kept_files)" = 1
	rm "${flag}"
	start_app
	check "and offered at the next start" grep -q recovery_found "${log}"
	kill_app

	mkdir "${work}/elsewhere"
	mv "${work}"/question_card.* "${work}/elsewhere/"
	document="${work}/elsewhere/question_card.shitae"
	program="${root}/target/debug/shitae" # the launcher opens the path it was written for
	start_app
	check "the document moved: its edits are offered there" grep -q '"moved_from"' "${log}"
	click "${restore[@]}"
	check "restored: kept once, under the new path" \
		grep -qF elsewhere/question_card.shitae "${kept}"/*.ron
	check "restored: the old copy is gone" test "$(kept_files)" = 1
	kill_app
} >"${out}/results.txt" # not a pipe: a subshell would lose the pids to stop
cat "${out}/results.txt"
sed -i "s|${work}|<work>|g;s|${root}|shitae|g;s|${HOME}|~|g" "${out}"/app-*.log
grep -q 'NO$' "${out}/results.txt" && exit 1
[[ "$(wc -l <"${out}/results.txt")" == 17 ]]
