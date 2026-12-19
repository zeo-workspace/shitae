#!/usr/bin/env bash
# The start screen, as the application menu opens it: on a private Xvfb display and a private
# D-Bus session, so no window or file dialog reaches the operator's desktop.
#
# Steps: no arguments -> start screen; a cancelled dialog changes nothing; "Empty screen" writes
# a design and opens it; the next start lists it under Recent, and a click opens it; the same
# name again is refused; a file that is not a design opens the start screen with the reason.
# Output: docs/proofs/start/ (results.txt, *.png).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [[ "${1:-}" != --inside ]]; then
	cargo build -q -p shitae
	exec dbus-run-session -- "${BASH_SOURCE[0]}" --inside
fi
out="${PWD}/docs/proofs/start"
binary="${PWD}/target/debug/shitae"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:163}"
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
Xvfb "${display}" -screen 0 1440x900x24 >/dev/null 2>&1 &
pids+=($!)
python3 scripts/fake-portal.py "${work}/answer" 2>"${work}/portal.log" &
pids+=($!)
: >"${work}/answer"
sleep 1
export DISPLAY="${display}" XDG_STATE_HOME="${work}/state" HOME="${work}"
unset WAYLAND_DISPLAY
: >"${out}/results.txt"
check() { # name, command...
	local name="$1" verdict=PASS
	shift
	"$@" || verdict=FAIL
	echo "${verdict} ${name}" | tee -a "${out}/results.txt"
}
start() { # log, arguments...
	local log="$1"
	shift
	"${binary}" "$@" 2>"${work}/${log}" &
	app=$!
	pids+=("${app}")
	for _ in $(seq 60); do
		xdotool search --onlyvisible --name Shitae >/dev/null 2>&1 && break
		sleep 0.1
	done
	sleep 1.5
}
click() {
	xdotool mousemove "$1" "$2" click 1
	sleep 1.5
}
shot() { import -window root "${out}/$1.png"; }
running() { kill -0 "${app}" 2>/dev/null; }
stop() {
	kill "${app}" 2>/dev/null || true
	wait "${app}" 2>/dev/null || true
}
titled() { xdotool search --onlyvisible --name "$1" >/dev/null 2>&1; }

start first.log
shot 1-start
check "no arguments: the start screen stays open" running
click 420 355
check "cancelled dialog: no design is opened" bash -c "! grep -q '\"event\":\"open\"' '${work}/first.log'"
echo "${work}/My screen" >"${work}/answer"
click 420 355
shot 2-new-design
check "new design: both files are written" test -f "${work}/My screen.shitae" -a -f "${work}/My screen.fixtures.ron"
check "new design: it loads without warnings" grep -q '"event":"load".*"warnings":"0"' "${work}/first.log"
check "new design: the editor replaces the start screen" test "$(xdotool search --onlyvisible --name Shitae | wc -l)" = 1
check "new design: the window is named after the file" titled "My screen.shitae"
stop

start second.log
shot 3-recent
click 420 355
shot 4-refused
check "the same name again: refused, nothing overwritten" grep -q 'already exists' "${work}/second.log"
click 800 385
check "recent: a click opens it" grep -q '"event":"load".*My screen.shitae' "${work}/second.log"
stop

rm "${work}/My screen.fixtures.ron"
start third.log "${work}/My screen.shitae"
check "no examples file: the design still opens" grep -q '"event":"load"' "${work}/third.log"
check "no examples file: none is written" test ! -e "${work}/My screen.fixtures.ron"
stop

start fourth.log "${work}/answer"
shot 5-not-a-design
check "not a design: the start screen says so" grep -q 'is not a .shitae design' "${work}/fourth.log"
check "not a design: it stays open" running
stop
! grep -q FAIL "${out}/results.txt"
