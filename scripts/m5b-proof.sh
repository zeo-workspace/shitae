#!/usr/bin/env bash
# M5 gaps proof: a Rust component's arguments in the Bindings panel, through the real window,
# on a private Xvfb display (never the operator's), driven by xdotool, on a temp copy of
# examples/question-card-project/ (the launcher bakes its document path in, so it is written
# for the copy).
#
# Steps: save untouched (A) -> Bindings -> select an option row (`qc-option`, the
# `option_row` component) -> bind `label` to props.title -> Unset `recommended` -> save (B)
# -> undo x2, save (C). Then the same document in plain `shitae` (no launcher): the panel
# lists the arguments the document sets and says why there is no signature.
# Pass: B binds label to props.title and no longer sets recommended, C == A byte for byte,
# and the app stayed alive. Output: docs/proofs/m5b-arguments/.
# Coordinates match the 1400x900 layout of 2026-12-19; a layout change moves them.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${PROOF_OUT:-${root}/docs/proofs/m5b-arguments}"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:167}"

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
document="${work}/question_card.shitae"

cargo build -q -p shitae -p shitae-launch
target/debug/shitae-launch --write-only "${work}/components" "${document}" \
	"${work}/question_card.fixtures.ron" >/dev/null 2>&1
# A target of its own: the example's would end up holding a launcher for this temp copy.
(cd "${work}" && CARGO_TARGET_DIR="${root}/target/m5b-launcher" cargo build -q)
launcher="${root}/target/m5b-launcher/debug/shitae-launcher"

Xvfb "${display}" -screen 0 1400x900x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1

log="${out}/app.log"
app_pid=""
# start_app <binary> [args...] — an allowlisted environment, never this shell's (which can
# hold tokens).
start_app() {
	env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
		XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" XDG_STATE_HOME="${work}/state" "$@" >"${log}" 2>&1 &
	pids+=("$!")
	app_pid="$!"
}
wait_count() {
	local pattern="$1" count="$2" waited=0 seen
	# The log may not exist yet: the app writes it once it starts.
	until
		seen="$(grep -cF -- "${pattern}" "${log}" 2>/dev/null)" || true
		((${seen:-0} >= count))
	do
		kill -0 "${app_pid}" 2>/dev/null || {
			echo "the app exited; see ${log}" >&2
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

start_app "${launcher}"
wait_count '"event":"load"' 1
sleep 2
x mousemove 700 600
save_as A
x mousemove 502 21 click 1 # Bindings tab
sleep 0.4
x mousemove 500 254 click 1 # the second option row on the canvas: qc-option
sleep 0.6
shot arguments
x mousemove 1115 153 click 1 # label: props.title
sleep 0.6
shot label-bound
x mousemove 1348 557 click 1 # recommended: Unset
sleep 0.6
shot recommended-unset
save_as B
x key --delay 100 ctrl+z ctrl+z
sleep 0.5
save_as C
launcher_alive="NO"
kill -0 "${app_pid}" 2>/dev/null && launcher_alive="yes"
kill "${app_pid}"
wait "${app_pid}" 2>/dev/null || true
cp "${log}" "${out}/launcher.log"

# Plain shitae has no registry: the panel can only list what the document sets.
start_app "${root}/target/debug/shitae" "${document}"
wait_count '"event":"load"' 1
sleep 2
x mousemove 502 21 click 1
sleep 0.4
x mousemove 500 254 click 1
sleep 0.6
shot without-launcher

# Layout-blind: whitespace and trailing commas out, so compact and pretty RON compare equal.
flat() { tr -d ' \n' <"$1" | sed -E 's/,([])}])/\1/g'; }
expected='Component(name:"option_row",props:{"label":"props.title","selected":"i==props.selected"})'
{
	grep -qF -- "${expected}" <(flat "${work}/B") &&
		echo "B: label bound to props.title, recommended unset, selected kept: yes" ||
		echo "B: label bound to props.title, recommended unset, selected kept: NO"
	cmp -s "${work}/A" "${work}/C" && echo "C == A after undo x2: yes" || echo "C == A after undo x2: NO"
	echo "launcher alive at the end: ${launcher_alive}"
} | tee "${out}/results.txt"
diff -u "${work}/A" "${work}/B" | sed "s|${work}/||" >"${out}/edits.diff" || true
grep -q 'NO' "${out}/results.txt" && exit 1
exit 0
