#!/usr/bin/env bash
# The inspector's small styles, in the real editor on a private Xvfb display (never the
# operator's), on a copy of examples/thread_list.shitae.
#
# 1. Nine clicks on the `title` layer write nine ops and change nothing else; undoing them all
#    gives the file back byte for byte, redoing them gives the edited one.
# 2. The same clicks again take the on/off ones away.
# 3. "mouse over" writes to the layer's hover style, not its base.
# 4. A layer placed over a corner stays there when it is selected.
# Output: docs/proofs/details/. Coordinates match the 1400x900 layout of 2026-12-20.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
out="${PWD}/docs/proofs/details"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:173}"
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}
cargo build -q -p shitae
work="$(mktemp -d)"
cp examples/thread_list.* "${work}/"
file="${work}/thread_list.shitae"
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
x() {
	DISPLAY="${display}" xdotool "$@"
	sleep 0.25
}
at() { x mousemove "$1" "$2" click 1; }
save() { # keep a copy of the saved file
	x key ctrl+s
	sleep 0.3
	cp "${file}" "${work}/$1"
}
shot() { DISPLAY="${display}" import -window root "${out}/$1.png"; }
open() {
	env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
		XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" XDG_STATE_HOME="${work}/state" \
		target/debug/shitae "${file}" >>"${out}/editor.log" 2>&1 &
	app="$!"
	pids+=("${app}")
	sleep 3
}
close() {
	kill "${app}"
	wait "${app}" 2>/dev/null || true
}
# ops <saved copy> <op>: how often an op is in it
ops() { { grep -oF -- "$2" "${work}/$1" || true; } | wc -l; }
to_the_end() { x mousemove 1250 600 click --repeat 40 --delay 15 5; }
toggles() {
	at 1141 306 # italic
	at 1202 306 # monospaced
	at 1237 340 # right
	at 1234 413 # line at the bottom
	at 1202 446 # medium shadow
	at 1141 512 # hand
}

: >"${out}/editor.log"
open
at 65 140 # the layer `title`
x type x  # ignored: no field is open
save original
to_the_end
toggles
at 1223 478 # opacity, next
# A value from data also shows further up, so the panel may move: back to its end.
at 1223 757 # fill color from data, next
to_the_end
at 1223 724 # height share, next
to_the_end
shot edited
save edited
written=('Italic' 'Mono' 'AlignText(Right)' 'BorderB(W1)' 'Shadow(Md)' 'Pointer' 'Opacity(80)' 'Palette("thread.unread")' 'H(Share("thread.unread"))')
for op in "${written[@]}"; do
	check "click writes ${op}" test "$(ops edited "${op}")" = "$(($(ops original "${op}") + 1))"
done
check "and nothing is removed" \
	test -z "$(diff <(tr -d ' \n' <"${work}/original" | tr ',' '\n' | sort) <(tr -d ' \n' <"${work}/edited" | tr ',' '\n' | sort) | grep '^<' | grep -v 'Truncate')"
x key --repeat 9 --delay 120 ctrl+z
save undone
check "nine undos give the file back" cmp -s "${work}/original" "${work}/undone"
x key --repeat 9 --delay 120 ctrl+shift+z
save redone
check "nine redos give the edit back" cmp -s "${work}/edited" "${work}/redone"
to_the_end
toggles
save cleared
for op in "${written[@]:0:6}"; do
	check "a second click removes ${op}" test "$(ops cleared "${op}")" = "$(ops original "${op}")"
done
close

cp examples/thread_list.shitae "${file}"
open
at 62 246   # the layer `tag`
at 1277 369 # mouse over
at 1223 729 # background, next
shot hover
save hover
check "mouse over: written to the hover style" grep -q 'hover: \[' "${work}/hover"
check "mouse over: the base keeps its background" test "$(ops hover 'Bg(Theme("surface"))')" = 1
at 391 63 # the example `long`
at 80 190 # the layer `unread`, placed over the corner
shot selected
at 52 277 # the layer `note`
shot unselected
# Where the badge is drawn: the box around its accent color and, on the selected one, the
# blue outline that covers its edge.
badge() {
	magick "${out}/$1.png" -crop 70x35+525+115 +repage -fill '#74ade8' -opaque '#6b9bf2' \
		-fill white +opaque '#74ade8' -trim -format '%wx%h%O' info:
}
check "a placed layer stays put when selected ($(badge unselected), $(badge selected))" test "$(badge selected)" = "$(badge unselected)"
close
check "no edit was refused" bash -c "! grep -q edit_refused '${out}/editor.log'"
sed -i "s|${work}|<work>|g" "${out}/editor.log"
exit "${failed}"
