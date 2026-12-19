#!/usr/bin/env bash
# M5 proof: a Rust component edited in its .rs redraws in Shitae's canvas, hot-patched,
# without a restart. Runs `shitae-launch` on examples/question-card-project (the editor with
# that project's `option_row` linked) on a private Xvfb display (never the operator's),
# edits RECOMMENDED_TAG in components/src/option_row.rs, and reads the component's own render
# log to see when, and what, it drew. The source is restored on exit.
# Pass: the launcher starts with the component registered and draws it; after the edit the
# new tag is drawn in about a second by the same process (no rebuild), and no render after
# the patch still draws the old tag. Output: docs/proofs/m5-launch/.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"
out="${PROOF_OUT:-${root}/docs/proofs/m5-launch}"
mkdir -p "${out}"
display="${PROOF_DISPLAY:-:166}"
first_build_timeout="${FIRST_BUILD_TIMEOUT:-2400}"
patch_timeout="${PATCH_TIMEOUT:-120}"
project="${root}/examples/question-card-project"
source_file="${project}/components/src/option_row.rs"
old_tag='Recommended'
new_tag='Suggested by Rust'

[[ -e "/tmp/.X11-unix/X${display#:}" ]] && {
	echo "display ${display} is taken" >&2
	exit 2
}
grep -qF "const RECOMMENDED_TAG: &str = \"${old_tag}\";" "${source_file}" || {
	echo "${source_file} does not hold the tag this proof edits" >&2
	exit 2
}

# A dx serving this project from an earlier run would watch the same files and write
# patches into the same target/dx/ against an app that no longer exists: the SIGSEGV of
# 2026-12-19 (docs/proofs/m5-launch/README.md). Found by working directory, not by name.
project_dx() {
	local pid
	for pid in $(pgrep -f 'dx serve' || true); do
		[[ "$(readlink "/proc/${pid}/cwd" 2>/dev/null)" == "${project}" ]] && echo "${pid}"
	done
	return 0
}
[[ -z "$(project_dx)" ]] || {
	echo "a dx already serves ${project} (pids: $(project_dx | tr '\n' ' ')); stop it first" >&2
	exit 2
}

cargo build -q -p shitae-launch
backup="$(mktemp)"
cp "${source_file}" "${backup}"
pids=()
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
	cp "${backup}" "${source_file}"
	rm -f "${backup}"
	for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done
	# dx does not stop the app it launched; match it by its build path, which is this run's.
	pkill -f "${project}/target/dx/" 2>/dev/null || true
	sleep 1
	local left
	left="$(project_dx | tr '\n' ' ')"
	[[ -z "${left}" ]] || echo "WARNING: dx still serving ${project} after the proof: ${left}" >&2
}
trap cleanup EXIT

now_ms() { date +%s%3N; }

Xvfb "${display}" -screen 0 1400x900x24 >/dev/null 2>&1 &
pids+=("$!")
sleep 1

start_ms="$(now_ms)"
# shitae-launch passes dx an allowlist of its own; it gets one too, never this shell's
# environment (which can hold tokens).
env -i PATH="${PATH}" HOME="${HOME}" LANG="${LANG:-C.UTF-8}" TMPDIR="${TMPDIR:-/tmp}" \
	DISPLAY="${display}" XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" XDG_STATE_HOME="${backup}.state" \
	"${root}/target/debug/shitae-launch" ${DX_VERBOSE:+--dx-verbose} "${project}/components" \
	"${project}/question_card.shitae" >"${out}/launch.log" 2>&1 &
pids+=("$!")
launch_pid="$!"

# wait_for <pattern> <timeout s> — poll the log every 10 ms; fail if the launch dies.
wait_for() {
	local pattern="$1" limit="$2" waited=0
	until grep -qF -- "${pattern}" "${out}/launch.log"; do
		kill -0 "${launch_pid}" 2>/dev/null || {
			echo "shitae-launch exited; see ${out}/launch.log" >&2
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
app_pids() { { pgrep -f "${project}/target/dx/" || true; } | sort | tr '\n' ' '; }

wait_for "\"tag\":\"${old_tag}\"" "${first_build_timeout}"
first_render_ms="$(now_ms)"
sleep 3
DISPLAY="${display}" import -window root "${out}/before.png"
pids_before="$(app_pids)"

edit_ms="$(now_ms)"
sed -i "s|const RECOMMENDED_TAG: &str = \"${old_tag}\";|const RECOMMENDED_TAG: \\&str = \"${new_tag}\";|" "${source_file}"
patched="yes"
wait_for "\"tag\":\"${new_tag}\"" "${patch_timeout}" || patched="NO"
patched_ms="$(now_ms)"
sleep 1
DISPLAY="${display}" import -window root "${out}/after.png"
DISPLAY="${display}" xdotool mousemove 427 21 click 1 # States tab: every fixture at once
sleep 1
DISPLAY="${display}" import -window root "${out}/states-after.png"
pids_after="$(app_pids)"

plain="$(sed 's/\x1b\[[0-9;]*m//g' "${out}/launch.log")"
builds="$(grep -c 'Build completed' <<<"${plain}" || true)"
patches="$(grep -c 'Hot-patching' <<<"${plain}" || true)"
crashed="$(grep -c 'exited with error' <<<"${plain}" || true)"
stale="$(sed -n '/Hot-patching/,$p' <<<"${plain}" | grep -c "\"tag\":\"${old_tag}\"" || true)"
yn() { "$@" && echo yes || echo NO; }
{
	echo "launcher written with option_row: $(yn grep -q '"event":"launcher_written".*"components":"option_row"' <<<"${plain}")"
	echo "editor started with the component registered: $(yn grep -q '"event":"start".*"components":"option_row"' <<<"${plain}")"
	echo "first build and first draw: $(((first_render_ms - start_ms) / 1000)) s"
	echo "edit saved -> new tag drawn: ${patched}, $((patched_ms - edit_ms)) ms"
	echo "hot patches: ${patches}, full builds: ${builds} (1 = the first build only)"
	echo "renders after the patch still drawing the old tag: ${stale}"
	echo "app crashes: ${crashed}$(grep -o 'exited with error: .*' <<<"${plain}" | head -1 | sed 's/^/ -- /')"
	echo "same process before and after (${pids_before}/ ${pids_after}): $(yn test "${pids_before}" == "${pids_after}")"
} | tee "${out}/results.txt"
# Strip the absolute home path from the kept log.
sed -i "s|${HOME}|~|g" "${out}/launch.log"
[[ "${patched}" == yes && "${crashed}" == 0 && "${builds}" == 1 && "${stale}" == 0 && "${pids_before}" == "${pids_after}" ]] &&
	grep -q '"components":"option_row"' "${out}/launch.log"
