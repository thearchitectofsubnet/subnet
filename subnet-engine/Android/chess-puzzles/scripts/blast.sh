#!/usr/bin/env bash
# The blast radius of this branch: `scripts/blast.sh [base]` prints every file that depends on a file changed
# since the merge base with <base> (default origin/main; committed, uncommitted and untracked changes count), one per
# line. Put it in a review's brief. The engine is the shared ~/.claude/skills/tools/blast.py: its header says what
# counts as depending and what it cannot see. The --src folders are where this repo's Python imports start from, the
# --js folders hold its JavaScript and TypeScript, the --jvm folders its Kotlin and Java (Android); add
# `--skip <folder>` for a place that imports everything. Written by the blast-install skill.
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1
BLAST_PY="${BLAST_PY:-$HOME/.claude/skills/tools/blast.py}"
[ -f "$BLAST_PY" ] || { echo "[blast] $BLAST_PY is missing. Get it with: git -C ~/.claude/skills pull" >&2; exit 1; }
base="$(git merge-base "${1:-origin/main}" HEAD)" || { echo "[blast] no merge base with ${1:-origin/main}" >&2; exit 1; }
changed="$(git diff --no-renames --name-only "$base" -- && git ls-files --others --exclude-standard)" || exit 1
python3 "$BLAST_PY" . --src . --jvm app --jvm core <<<"$changed"
