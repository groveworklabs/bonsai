#!/bin/bash
# A project with a branch that nobody has checked out. The remote, a folder inside .git, has
# its first commit, and the other two are nowhere else.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git init -q --bare -b main .git/server.git
git config user.name "Example Developer"
git config user.email "developer@example.com"
git remote add origin .git/server.git
echo 'def orders(): return []' >orders.py
git add .
git commit -qm 'Start the shop'
git push -q -u origin main
git switch -qc feat/export
echo 'def export(rows): return ",".join(rows)' >export.py
git add .
git commit -qm 'Export the orders'
git push -q -u origin feat/export
echo 'def header(): return "number,date,total"' >>export.py
git commit -qam 'Add a header'
echo 'def escape(value): return value.replace(",", ";")' >>export.py
git commit -qam 'Escape the commas'
git switch -q main
