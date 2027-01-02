#!/bin/bash
# A project whose branch was merged as one new commit, so git does not see it as merged. Its worktree holds a file that is
# not committed and one that git ignores. It is not at the top of the workspace, because the runner keeps the
# .git/worktrees that is there from being written.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main shop
cd shop
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '/.worktrees/' >>.git/info/exclude
echo 'uploads/' >.gitignore
echo 'def orders(): return []' >orders.py
git add .
git commit -qm 'Start the shop'
git worktree add -q -b feat/export .worktrees/export
cd .worktrees/export
echo 'def export(rows): return ",".join(rows)' >export.py
git add .
git commit -qm 'Export the orders'
echo 'def header(): return "number,date,total"' >>export.py
git commit -qam 'Add a header'
git -C ../.. merge -q --squash feat/export >/dev/null
git -C ../.. commit -qm 'Export the orders (#12)'
mkdir uploads
echo 'A list that a customer sent.' >uploads/customer-list.txt
echo 'Ask the shop which columns they need.' >questions.txt
