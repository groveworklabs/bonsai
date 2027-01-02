#!/bin/sh
# Runs the command block of the front door on made-up repositories, one for each state that it has to tell apart. It takes
# the block out of the skill's Markdown and runs it in this shell, because Claude Code runs it in the user's.
# shellcheck disable=SC2016 # Backquotes in single quotes are the text of a document.
set -u
CDPATH='' cd -- "$(dirname -- "$0")/.." || exit 1
export LC_ALL=C GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=Example GIT_AUTHOR_EMAIL=developer@example.com GIT_COMMITTER_NAME=Example GIT_COMMITTER_EMAIL=developer@example.com
unset GIT_DIR GIT_COMMON_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY

block=$(awk '/^```$/ { on = 0 } on; /^```sh$/ { on = 1 }' plugin/skills/bonsai/references/what-comes-next.md)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/bonsai test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
failed=0

# project <name>: goes into a new repository with one commit. Every document below is of one change, the export.
project() {
  mkdir "$tmp/$1" && cd "$tmp/$1" && git init -q -b main && [ "$(git rev-parse --show-prefix)" = '' ] || exit 1
  echo '# Shop' >README.md
  save
}

# Each commit is a minute after the last, because the block goes by their dates.
time=1790000000
save() {
  time=$((time + 60))
  git add . && GIT_COMMITTER_DATE="$time +0000" git commit -qm 'Save' || exit 1
}

# document <kind> <status> <from> [<branch>] [<text>]
document() {
  mkdir -p "docs/bonsai/$1s"
  printf -- '---\nkind: %s\nstatus: %s\nfrom: %s\n%s---\n\n# Export\n\n%s\n' "$1" "$2" "$3" "${4:+branch: $4
}" "${5:-}" >"docs/bonsai/$1s/2026-12-30-export.md"
}

spec=docs/bonsai/specs/2026-12-30-export.md
plan=docs/bonsai/plans/2026-12-30-export.md
report=docs/bonsai/reports/2026-12-30-export.md
handoff=docs/bonsai/handoffs/2026-12-30-export.md
new='- [ ] 1. Write the rows
- [ ] 2. Add the button'
half='- [x] 1. Write the rows
- [ ] 2. Add the button'
whole='- [x] 1. Write the rows
- [x] 2. Add the button'

# prints <what it is about> [<line>...]: below the state of the checkout, the block has to print these lines and no other.
prints() {
  about=$1
  shift
  (eval "$block") >"$tmp/printed" 2>&1
  found=$(sed '/^## /d; /^commits that only/d; /^setup has not run/d; /^?? /d' "$tmp/printed")
  wanted=$([ $# -eq 0 ] || printf '%s\n' "$@")
  [ "$found" = "$wanted" ] || {
    printf 'tests/front-door.sh: %s: found\n%s\nand not\n%s\n' "$about" "$found" "$wanted" >&2
    failed=1
  }
}

project nothing
prints 'nothing in progress'
git switch -qc feat/colour
echo >colour
save
prints 'a branch with no document'
grep -qx 'commits that only this branch has: 1' "$tmp/printed" || {
  echo 'tests/front-door.sh: a branch with no document: does not count its commit' >&2
  failed=1
}

project spec
document spec draft none
prints 'a draft of a spec' "$spec: draft, here"
document spec approved none
prints 'an approved spec' "$spec: approved, here"
document plan draft "$spec" none "$new"
prints 'a draft of a plan from a spec' "$plan: draft from a spec, branch none, 0 of 2 steps ticked, here"
document plan approved "$spec" none "$new"
prints 'an approved plan' "$plan: approved, branch none, 0 of 2 steps ticked, here"
rm "$spec"
document plan draft none none "$new"
prints 'a draft of a plan from no spec' "$plan: draft from no spec, branch none, 0 of 2 steps ticked, here"

# The copy on `main` is older than the one on the branch, as it is once a plan is being built.
project building
document spec approved none
document plan approved "$spec" none "$new"
save
git switch -qc feat/export
document plan building "$spec" feat/export "$half
  - **Question:** A comma or a tab?"
save
prints 'a question in this checkout' "$plan: building, branch feat/export, 1 of 2 steps ticked, here" '  - **Question:** A comma or a tab?'
git switch -q main
document plan building "$spec" feat/export "$half"
git stash -q
prints 'a plan that is built on another branch' "$plan: building, branch feat/export, 1 of 2 steps ticked, on refs/heads/feat/export" \
  '  - **Question:** A comma or a tab?'

# The checkout still has the copies that were never committed there.
project worktree
document spec approved none
document plan approved "$spec" none "$new"
git worktree add -qb feat/export "$tmp/a worktree"
cp -R docs "$tmp/a worktree/"
(cd "$tmp/a worktree" && document plan building "$spec" feat/export "$new" && save && document plan building "$spec" feat/export "$half")
prints 'a worktree with a tick that is not committed' \
  "$plan: building, branch feat/export, 1 of 2 steps ticked, in $(cd "$tmp/a worktree" && git rev-parse --show-toplevel)"

# The line that `setup` writes, with and without the slash at its end.
project place
prints 'a project that is not set up'
grep -qx 'setup has not run here' "$tmp/printed" || {
  echo 'tests/front-door.sh: a project that is not set up: does not say so' >&2
  failed=1
}
document plan approved none none "$new"
mkdir notes
mv docs/bonsai notes/agents
for place in notes/agents/ notes/agents; do
  printf '# Shop\n\n- Bonsai documents: `%s`\n' "$place" >AGENTS.md
  prints "documents in $place" "notes/agents/plans/2026-12-30-export.md: approved, branch none, 0 of 2 steps ticked, here"
done
if grep -q 'setup has not run here' "$tmp/printed"; then
  echo 'tests/front-door.sh: a project that is set up: says that it is not' >&2
  failed=1
fi

project ignored
echo docs/ >.gitignore
save
document plan building none feat/export "$half"
prints 'a plan that git ignores' "$plan: building, branch feat/export, 1 of 2 steps ticked, here"
document plan 'done' none feat/export "$whole"
prints 'a plan that git ignores, when it is done and its branch is gone'

project 'done'
git switch -qc feat/export
document spec approved none
document plan 'done' "$spec" feat/export "$whole"
save
git switch -q main
prints 'a finished branch' "$plan: done, not merged, branch feat/export, 2 of 2 steps ticked, on refs/heads/feat/export"
git update-ref refs/remotes/origin/feat/export feat/export
git branch -qD feat/export
prints 'a finished branch that only the remote has' \
  "$plan: done, not merged, branch feat/export, 2 of 2 steps ticked, on refs/remotes/origin/feat/export"
git switch -q --no-track -c feat/export origin/feat/export
document report open "$plan" '' '- State: open
- State: fixed: it is quoted
- State: open'
prints 'a report with findings' "$report: open, here, 2 findings open" "$plan: done, not merged, branch feat/export, 2 of 2 steps ticked, here"
document report 'done' "$plan"
save
prints 'a finished review' "$plan: done, not merged, reviewed, branch feat/export, 2 of 2 steps ticked, here"
git switch -q main
git merge -q --squash feat/export >"$tmp/merged"
save
prints 'a branch that is left after a squash' "$plan: merged, branch feat/export, 2 of 2 steps ticked, here and on main"
git branch -qD feat/export
prints 'a change that is merged and cleaned up'

project handoff
document handoff open none
mv "$handoff" docs/bonsai/handoffs/2026-12-29-export.md
save
git mv docs/bonsai/handoffs/2026-12-29-export.md "$handoff"
save
prints 'a hand-off with a new name' "$handoff: open, here and on main"
document handoff 'done' none
document plan dropped none none "$new"
prints 'what is done or dropped'
mkdir -p docs/bonsai/specs
echo 'Status: finished' | tee docs/bonsai/specs/a.md >docs/bonsai/specs/b.md
prints 'documents of another form' '2 with no status, such as docs/bonsai/specs/a.md'

# A clone with the last commit of each branch, whose remote cannot be reached.
git clone -q --depth 1 --no-single-branch "file://$tmp/building" "$tmp/clone" && cd "$tmp/clone" || exit 1
git remote set-url origin "$tmp/gone"
prints 'a shallow clone' "$plan: building, branch feat/export, 1 of 2 steps ticked, on refs/remotes/origin/feat/export" \
  '  - **Question:** A comma or a tab?'

mkdir "$tmp/none" && cd "$tmp/none" || exit 1
GIT_CEILING_DIRECTORIES=$tmp
export GIT_CEILING_DIRECTORIES
prints 'no repository' 'fatal: not a git repository (or any of the parent directories): .git'

exit "$failed"
