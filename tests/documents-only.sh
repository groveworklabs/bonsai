#!/bin/sh
# Tests scripts/documents-only.sh, which decides whether CI may skip the macOS tests.

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 1

failures=0
# answer <skip | run> <file>...: what CI does with the macOS tests when these files change.
answer() {
  expected=$1
  shift
  actual=run
  printf '%s\n' "$@" | "$root/scripts/documents-only.sh" && actual=skip
  [ "$actual" = "$expected" ] && return
  echo "FAIL: $actual, not $expected: $*"
  failures=$((failures + 1))
}

answer skip README.md
answer skip docs/ROADMAP.md docs/adr/0001-markdown-skills-rust-engine-plugin.md AGENTS.md
answer skip plugin/skills/bonsai/SKILL.md evals/lists-the-skills/prompt.md

answer run engine/src/lib.rs
answer run README.md docs/PRODUCT.md engine/src/lib.rs
answer run engine/src/lib.rs README.md
# The engine's tests read the one, and the launcher prints the other.
answer run docs/guard-list.md
answer run README.md docs/guard-list.md docs/ROADMAP.md
answer skip docs/guard-list.md.md docs/old/guard-list.md
answer run plugin/standing-rules.md
answer run plugin/skills/style/directions.json
answer run plugin/launcher
answer run tests/launcher.sh
answer run scripts/documents-only.sh
answer run .github/workflows/ci.yml
answer run Makefile
answer run plugin/docs/notes.md
answer run README.md.sh
# Git puts a name with an unusual character in quotes.
answer run '"docs/caf\303\251.md"'
# Nothing to go by: an empty line, and no line at all.
answer run ''
if "$root/scripts/documents-only.sh" </dev/null; then
  echo "FAIL: skip, not run: no input"
  failures=$((failures + 1))
fi

exit "$failures"
