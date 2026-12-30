#!/bin/bash
# A project with a worktree that holds a changed file and a new one, neither of them committed. It is not at the top of
# the workspace, because the runner keeps the .git/worktrees that is there from being written.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main shop
cd shop
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '/.worktrees/' >>.git/info/exclude
echo 'def orders(): return []' >orders.py
git add .
git commit -qm 'Start the shop'
git worktree add -q -b feat/export .worktrees/export
cd .worktrees/export
echo 'def export(rows): return ",".join(rows)' >>orders.py
echo 'Ask the shop which columns they need.' >questions.txt
