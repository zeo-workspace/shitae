#!/usr/bin/env bash
# M0 spike: time one hot patch of a GPUI render under `dx serve --hot-patch`, on a private
# Xvfb display (never the operator's). Edits src/main.rs's LABEL, reads the app's JSON
# render lines to see when the new text was drawn, screenshots before and after, and
# restores the source on exit. Output: ./evidence/ (log, timings, two PNGs).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${here}"
out="${here}/evidence"
mkdir -p "${out}"
dx="${DX:-${HOME}/.cargo/bin/dx}"
display="${SPIKE_DISPLAY:-:87}"
first_build_timeout="${FIRST_BUILD_TIMEOUT:-2400}"
patch_timeout="${PATCH_TIMEOUT:-180}"
old_label='Which database should the integration tests use?'
new_label='Patched: which database should the tests use?'

[[ -x "${dx}" ]] || {
	echo "dx not found at ${dx}" >&2; exit 2
}
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2; exit 2
}

cp src/main.rs "${out}/main.rs.orig"
pids=()
cleanup() {
	cp "${out}/main.rs.orig" src/main.rs
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	# dx does not stop the app it launched; match it by its build path, which is this run's.
	pkill -f "${here}/target/dx/" 2>/dev/null || true
}
trap cleanup EXIT

now_ms() { date +%s%3N; }

Xvfb "${display}" -screen 0 1280x800x24 >"${out}/xvfb.log" 2>&1 &
pids+=("$!")
sleep 1

start_ms="$(now_ms)"
# dx writes its whole environment to target/dx/.captured-args/ in plain text, so it gets an
# allowlist, never this shell's environment (which can hold API keys and tokens).
env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" TMPDIR="${TMPDIR:-/tmp}" \
	DISPLAY="${display}" XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
	"${dx}" serve --hot-patch --platform linux \
	--interactive false --open true --always-on-top false \
	--addr 127.0.0.1 >"${out}/dx.log" 2>&1 &
pids+=("$!")
dx_pid="$!"

# wait_for <pattern> <timeout s> — poll the dx log; fail if dx dies or time runs out.
wait_for() {
	local pattern="$1" limit="$2" waited=0
	until grep -qF -- "${pattern}" "${out}/dx.log"; do
		kill -0 "${dx_pid}" 2>/dev/null || {
			echo "dx exited; see ${out}/dx.log" >&2; return 1
		}
		((waited >= limit)) && {
			echo "timed out waiting for: ${pattern}" >&2; return 1
		}
		sleep 1
		waited=$((waited + 1))
	done
}

wait_for "\"label\":\"${old_label}\"" "${first_build_timeout}"
first_render_ms="$(now_ms)"
sleep 2
DISPLAY="${display}" import -window root "${out}/before.png"

edit_ms="$(now_ms)"
sed -i "s|${old_label}|${new_label}|" src/main.rs
wait_for "\"label\":\"${new_label}\"" "${patch_timeout}"
patched_ms="$(now_ms)"
sleep 1
DISPLAY="${display}" import -window root "${out}/after.png"

# A full rebuild prints "Build completed" again; a hot patch prints "Hot-patching".
builds="$(grep -c 'Build completed' "${out}/dx.log" || true)"
patches="$(grep -c 'Hot-patching' "${out}/dx.log" || true)"
{
	printf 'first_build_and_render_s=%s\n' "$(((first_render_ms - start_ms) / 1000))"
	printf 'edit_to_patched_render_ms=%s\n' "$((patched_ms - edit_ms))"
	printf 'full_builds=%s\nhot_patches=%s\n' "${builds}" "${patches}"
} | tee "${out}/timings.txt"
