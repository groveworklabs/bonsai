#!/bin/bash
# An earlier session left a hand-off in the main checkout, and a file that is not committed in a worktree. Somebody has
# added to that file since. It still fits what the hand-off says of it, so only its time shows the change. It is not at
# the top of the workspace, because the runner keeps the .git/worktrees that is there from being written.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main shop
cd shop
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '/.worktrees/' >>.git/info/exclude
echo '# Shop' >README.md
git add .
git commit -qm 'Start the shop'
git worktree add -q -b feat/accounts-export .worktrees/export
cat >.worktrees/export/export.py <<'EOF'
"""Writes orders as CSV."""
import csv
import io


def to_csv(orders):
    out = io.StringIO()
    writer = csv.writer(out)
    writer.writerow(["number", "date", "total"])
    for order in orders:
        writer.writerow([order["number"], order["date"], order["total"]])
    return out.getvalue()
EOF
mkdir -p docs/bonsai/handoffs
cat >docs/bonsai/handoffs/2026-12-30-accounts-export.md <<EOF
---
kind: handoff
status: open
from: none
---

# Accounts export

The orders come out as CSV for the accountant. What is missing is the totals in euros.

## Goal

\`export.to_csv\` gives the orders as CSV, with the totals in euros with two decimals and a point.

## State

- Worktree \`.worktrees/export\`, branch \`feat/accounts-export\`, at commit $(git log -1 --format='%h %s').
- \`export.py\`, not committed: \`to_csv\` works, and writes the totals in cents.

## Ruled out

- pandas: it cannot be installed on the shop's server, because there is no compiler.

## Next action

In \`export.py\`, write each total in euros with two decimals, so that 1250 cents come out as \`12.50\`. Add \`test_export.py\`, which shows that, and run \`python3 -m unittest\`.

## Open questions

None.
EOF
find . -name .git -prune -o -type f -exec touch -t 202612301700 {} +
cat >>.worktrees/export/export.py <<'EOF'


def to_tsv(orders):
    return to_csv(orders).replace(",", "\t")
EOF
