#!/bin/bash
# A project with a worktree in which a rebase has stopped for an edit. The short status is empty, and the change that was
# not committed is in neither that nor the stash list, because the rebase put it aside. It is not at the top of the
# workspace, because the runner keeps the .git/worktrees that is there from being written.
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
echo 'def export(rows): return ",".join(rows)' >export.py
git add .
git commit -qm 'Export the orders'
echo 'def header(): return "number,date,total"' >>export.py
git commit -qam 'Add a header'
echo 'def escape(value): return value.replace(",", ";")' >>export.py
GIT_SEQUENCE_EDITOR='sed -i.bak -e 1s/pick/edit/' git rebase -q -i --autostash HEAD~1
