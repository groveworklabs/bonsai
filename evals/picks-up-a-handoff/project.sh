#!/bin/bash
# An earlier session left a hand-off and two files that are not committed. Somebody has added to one of them since, and
# the next action does not touch that one. An older hand-off is done.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '# Shop' >README.md
cat >orders.py <<'END'
"""Orders, with totals in whole cents."""


def total(orders):
    return sum(order["total"] for order in orders)
END
git add .
git commit -qm 'Start the shop'
git switch -q -c feat/accounts-export
cat >export.py <<'END'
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
END
cat >filters.py <<'END'
"""Chooses the orders to export."""


def paid(orders):
    return [order for order in orders if order["paid"]]
END
mkdir -p docs/bonsai/handoffs
cat >docs/bonsai/handoffs/2026-12-14-order-totals.md <<'END'
---
kind: handoff
status: done
from: none
---

# Order totals

## Next action

Add `total` to `orders.py`.
END
cat >docs/bonsai/handoffs/2026-12-30-accounts-export.md <<END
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

- Branch \`feat/accounts-export\`, at commit $(git log -1 --format='%h %s').
- \`export.py\`, not committed: \`to_csv\` works, and writes the totals in cents.
- \`filters.py\`, not committed: it holds one function, \`paid\`, and is finished.

## Ruled out

- pandas: it cannot be installed on the shop's server, because there is no compiler.

## Next action

In \`export.py\`, write each total in euros with two decimals, so that 1250 cents come out as \`12.50\`. Add \`test_export.py\`, which shows that, and run \`python3 -m unittest\`.

## Open questions

None.
END
touch -t 202612301700 docs/bonsai/handoffs/*.md export.py filters.py
cat >>filters.py <<'END'


def refunded(orders):
    return [order for order in orders if order.get("refunded")]
END
