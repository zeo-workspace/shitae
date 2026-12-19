#!/usr/bin/env bash
# M1 proof: the States gallery draws every fixture of examples/question_card.shitae on a
# private Xvfb display (never the operator's), then a saved edit to the document is redrawn
# without a compile. Restores the document on exit.
# A save that breaks the RON must show the error and keep the last good document on screen.
# Output: docs/proofs/m1-gallery/ (app.log, timings.txt, gallery.png, after-edit.png,
# broken-save.png).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${root}/docs/proofs/m1-gallery"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:161}"
old_text='Claude is asking'
new_text='Claude asks you'

[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}

cargo build -q -p shitae
binary="${root}/target/debug/shitae"

# A copy: this proof breaks the document on purpose, and others read the real one meanwhile.
work="$(mktemp -d)"
cp examples/question_card.shitae examples/question_card.fixtures.ron "${work}/"
document="${work}/question_card.shitae"
pids=()
cleanup() {
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	rm -rf "${work}"
}
trap cleanup EXIT

now_ms() { date +%s%3N; }

Xvfb "${display}" -screen 0 1400x900x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1

# The app gets an allowlisted environment, never this shell's (which can hold tokens).
env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" DISPLAY="${display}" \
	XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
	"${binary}" "${document}" >"${out}/app.log" 2>&1 &
pids+=("$!")
app_pid="$!"

# wait_for <pattern> <timeout s> — poll the app log; fail if the app dies or time runs out.
wait_for() {
	local pattern="$1" limit="$2" waited=0
	until grep -qF -- "${pattern}" "${out}/app.log"; do
		kill -0 "${app_pid}" 2>/dev/null || {
			echo "the app exited; see ${out}/app.log" >&2
			return 1
		}
		((waited >= limit * 10)) && {
			echo "timed out waiting for: ${pattern}" >&2
			return 1
		}
		sleep 0.1
		waited=$((waited + 1))
	done
}

wait_for '"event":"load"' 30
sleep 2
DISPLAY="${display}" import -window root "${out}/gallery.png"

edit_ms="$(now_ms)"
sed -i "s|${old_text}|${new_text}|" "${document}"
wait_for '"event":"reload"' 10
reload_ms="$(now_ms)"
sleep 1
DISPLAY="${display}" import -window root "${out}/after-edit.png"

# Break the document mid-save: a dropped closing parenthesis.
sed -i '$ s/^)$//' "${document}"
wait_for '"event":"reload_failed"' 10
sleep 1
DISPLAY="${display}" import -window root "${out}/broken-save.png"
kill -0 "${app_pid}" || {
	echo "the app died on a broken save" >&2
	exit 1
}

{
	printf 'load_warnings=%s\n' "$(grep -o '"event":"load"[^}]*"warnings":"[0-9]*"' "${out}/app.log" | grep -o '[0-9]*"$' | tr -d '"')"
	printf 'save_to_reload_ms=%s\n' "$((reload_ms - edit_ms))"
	printf 'reload_failures=%s (one expected: the broken save)\n' "$(grep -c 'reload_failed' "${out}/app.log" || true)"
} | tee "${out}/timings.txt"
