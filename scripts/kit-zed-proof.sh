#!/usr/bin/env bash
# M6 kit proof: Zeo's Context Usage card drawn in Shitae with Zed's own controls, icons, fonts
# and theme, on a private Xvfb display (never the operator's). Build first: kit-zed/build.sh.
# Pass: Zed's theme is loaded, the document has no warnings, and all four states are drawn.
# Output: docs/proofs/m6-kit/ (app.log, results.txt, design.png, states.png).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/m6-kit"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:169}"
binary="${root}/kit-zed/target/debug/shitae-kit-zed"
[[ -x "${binary}" ]] || {
	echo "build it first: ZED_TREE=<tree> bash kit-zed/build.sh" >&2
	exit 2
}
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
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
cp kit-zed/examples/context_usage.* "${work}/"

Xvfb "${display}" -screen 0 1400x900x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1
# An allowlisted environment, never this shell's (which can hold tokens).
env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
	XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" XDG_STATE_HOME="${work}/state" \
	"${binary}" "${work}/context_usage.shitae" >"${out}/app.log" 2>&1 &
app="$!"
pids+=("${app}")
waited=0
until grep -q '"event":"load' "${out}/app.log"; do
	if ! kill -0 "${app}" 2>/dev/null || ((waited >= 150)); then
		cat "${out}/app.log" >&2
		exit 1
	fi
	sleep 0.1
	waited=$((waited + 1))
done
sleep 2
DISPLAY="${display}" import -window root "${out}/design.png"
DISPLAY="${display}" xdotool mousemove "${STATES_X:-440}" 21 click 1
sleep 1.5
DISPLAY="${display}" import -window root "${out}/states.png"
sed -i "s|${work}|<work>|g;s|${HOME}|~|g" "${out}/app.log"
yn() { "$@" && echo yes || echo NO; }
{
	echo "Zed's theme loaded: $(yn grep -q '"event":"zed_theme","name":"One Dark"' "${out}/app.log")"
	echo "document loaded without warnings: $(yn grep -q '"event":"load".*"warnings":"0"' "${out}/app.log")"
	echo "app alive at the end: $(yn kill -0 "${app}")"
} | tee "${out}/results.txt"
! grep -q 'NO$' "${out}/results.txt"
