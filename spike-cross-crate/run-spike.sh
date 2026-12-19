#!/usr/bin/env bash
# M5.1 spike: time one hot patch of a component that lives in a second workspace crate
# (`widgets`), drawn by a view in a library crate that never changes (`host`) through a
# function pointer the binary (`app`) registered, under `dx serve --hot-patch`, on a private
# Xvfb display (never the operator's). SPIKE_CALL=direct|hot picks how the host calls it. Edits widgets/src/lib.rs's ROW_LABEL, reads
# the component's JSON render lines to see when the new text was drawn, screenshots before
# and after, and restores the source on exit. Output: ./evidence/.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${here}"
call="${SPIKE_CALL:-direct}"
out="${here}/evidence-${SPIKE_RUN:-2-${call}}"
mkdir -p "${out}"
dx="${DX:-${HOME}/.cargo/bin/dx}"
display="${SPIKE_DISPLAY:-:87}"
first_build_timeout="${FIRST_BUILD_TIMEOUT:-2400}"
patch_timeout="${PATCH_TIMEOUT:-240}"
source_file="${SPIKE_SOURCE:-widgets/src/lib.rs}"
old_label='Postgres in a container'
new_label='Patched across crates: Postgres'

[[ -x "${dx}" ]] || {
	echo "dx not found at ${dx}" >&2
	exit 2
}
[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}

cp "${source_file}" "${out}/lib.rs.orig"
pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
	cp "${out}/lib.rs.orig" "${source_file}"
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
	DISPLAY="${display}" XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" SPIKE_CALL="${call}" \
	"${dx}" serve --hot-patch --platform linux --package spike-app \
	--interactive false --open true --always-on-top false \
	--addr 127.0.0.1 ${DX_VERBOSE:+--verbose} >"${out}/dx.log" 2>&1 &
pids+=("$!")
dx_pid="$!"

# wait_for <pattern> <timeout s> — poll the dx log; fail if dx dies or time runs out.
wait_for() {
	local pattern="$1" limit="$2" waited=0
	until grep -qF -- "${pattern}" "${out}/dx.log"; do
		kill -0 "${dx_pid}" 2>/dev/null || {
			echo "dx exited; see ${out}/dx.log" >&2
			return 1
		}
		((waited * 10 >= limit * 1000)) && {
			echo "timed out waiting for: ${pattern}" >&2
			return 1
		}
		sleep 0.01
		waited=$((waited + 1))
	done
}

wait_for "\"label\":\"${old_label}\"" "${first_build_timeout}"
first_render_ms="$(now_ms)"
sleep 3
DISPLAY="${display}" import -window root "${out}/before.png"
app_pids_before="$(pgrep -f "${here}/target/dx/" | sort | tr '\n' ' ')"

edit_ms="$(now_ms)"
sed -i "s|${old_label}|${new_label}|" "${source_file}"
# The window redraws on its own only when something asks; GPUI's hot reload refreshes every
# window after a patch, which is what this waits for.
patched="yes"
wait_for "\"label\":\"${new_label}\"" "${patch_timeout}" || patched="NO"
patched_ms="$(now_ms)"
sleep 1
DISPLAY="${display}" import -window root "${out}/after.png"
app_pids_after="$(pgrep -f "${here}/target/dx/" | sort | tr '\n' ' ')"

# A full rebuild prints "Build completed" again and restarts the app (a new pid); a hot
# patch prints "Hot-patching" and keeps the process.
builds="$(grep -c 'Build completed' "${out}/dx.log" || true)"
patches="$(grep -c 'Hot-patching' "${out}/dx.log" || true)"
{
	printf 'first_build_and_render_s=%s\n' "$(((first_render_ms - start_ms) / 1000))"
	printf 'call=%s\nnew_label_drawn=%s\n' "${call}" "${patched}"
	printf 'edit_to_patched_render_ms=%s\n' "$((patched_ms - edit_ms))"
	printf 'renders_after_patch_with_old_label=%s\n' "$(sed -n '/Hot-patching/,$p' "${out}/dx.log" | grep -c "\"label\":\"${old_label}\"" || true)"
	printf 'full_builds=%s\nhot_patches=%s\n' "${builds}" "${patches}"
	printf 'app_pids_before=%s\napp_pids_after=%s\n' "${app_pids_before}" "${app_pids_after}"
	[[ "${app_pids_before}" == "${app_pids_after}" ]] && echo "same_process=yes" || echo "same_process=NO"
} | tee "${out}/timings.txt"
