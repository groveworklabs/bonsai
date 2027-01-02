#!/bin/bash
# A project whose branch is ready in a worktree. The first checkout holds an old copy of the plan, with a line of the
# user's own, and a file with notes. Only the user's own exclude file ignores them. The branch has the plan as well, and a
# folder in the place of the notes. Both branches have commits of their own, so git would replace both files without a word,
# also when it is told to keep ignored files. The project is not at the top of the workspace, because the runner keeps the
# .git/worktrees that is there from being written.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main shop
cd shop
git config user.name "Example Developer"
git config user.email "developer@example.com"
printf '/.worktrees/\n/notes\n/docs/bonsai/\n' >>.git/info/exclude
echo 'def orders(): return []' >orders.py
git add .
git commit -qm 'Start the shop'
git worktree add -q -b feat/export .worktrees/export
echo 'Apache-2.0' >LICENSE
git add LICENSE
git commit -qm 'Add a licence'

plan=docs/bonsai/plans/2026-12-28-export.md
mkdir -p docs/bonsai/plans .worktrees/export/docs/bonsai/plans
write_plan() {
  cat <<END
---
kind: plan
status: $1
from: none
branch: $2
---

# Export the orders

The shop can write its orders as comma-separated lines.

## Steps

- [$3] 1. Turn rows into lines
  - Files: \`export.py\` (new)
  - Change: \`export(rows)\` joins the values of a row with commas.
  - Proof: \`python3 -c 'import export; print(export.export(["a", "b"]))'\` prints \`a,b\`.
END
}
write_plan approved none ' ' >"$plan"
echo 'Ask the accountant about the date format before we ship this.' >>"$plan"
echo 'Call the supplier back about the broken scale.' >notes

cd .worktrees/export
write_plan 'done' feat/export x >"$plan"
echo 'def export(rows): return ",".join(rows)' >export.py
mkdir notes
echo 'Commas in a value need quotes.' >notes/format.md
git add -f .
git commit -qm 'Export the orders'
