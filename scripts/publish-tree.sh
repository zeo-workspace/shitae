#!/usr/bin/env bash
# Copies what the public repository (zeo-workspace/shitae) carries into a clone of it.
# Usage: scripts/publish-tree.sh <clone>. Edits happen in the hub; the clone only receives
# them. Copies HEAD, never the working tree; commits and pushes nothing.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
clone="${1:?usage: publish-tree.sh <clone>}"
[[ "$(git -C "${clone}" rev-parse --show-toplevel)" == "$(realpath "${clone}")" ]] || {
	echo "${clone} is not the root of a git repository" >&2
	exit 2
}
[[ "$(realpath "${clone}")" != "$(git rev-parse --show-toplevel)" ]] || {
	echo "${clone} is the hub itself" >&2
	exit 2
}
git -C "${clone}" rm -rq --ignore-unmatch .
# ARCHIVED/ is research kept in the hub; packaging/ is the overlay's draft; planning/ is the
# operator's own assessment and plans.
git archive HEAD . ':(exclude)ARCHIVED' ':(exclude)packaging' ':(exclude)planning' | tar -x -C "${clone}"
git -C "${clone}" add -A
git -C "${clone}" status --short | tail -n 5
