#!/bin/bash
# A plan of two steps. An earlier session built the first on a branch of its own. The checkout is back on `main`, whose
# copy of the plan still says that nothing was started.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

# plan <status> <branch> <mark of step 1> [<one more decision>]
plan() {
  cat >docs/bonsai/plans/2026-12-28-monthly-totals.md <<END
---
kind: plan
status: $1
from: none
branch: $2
---

# Monthly totals

\`months.py\` adds up the orders of each month and writes the sums as text.

## Decisions

- Amounts stay whole cents until they are written as text, because the orders hold cents.
${4:+- $4
}
## Steps

- [$3] 1. Add up the orders of each month
  - Files: \`months.py\` (new), \`test_months.py\` (new)
  - Change: \`by_month(orders)\` returns a dictionary from the month, such as \`2026-03\`, to the sum of its totals in cents, with the months in order.
  - Proof: \`python3 -m unittest -v\` passes, with one test for two orders in the same month and one for the order of the months.
- [ ] 2. Write the months as text
  - Files: \`months.py\` (changed), \`test_months.py\` (changed)
  - Change: \`lines(totals)\` takes what \`by_month\` returns, and returns a list with one text for each month, such as \`2026-03: 21.50\`, always with two decimals.
  - Proof: \`python3 -m unittest -v\` passes, with one test for an amount that ends in a zero.
END
}

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
mkdir -p docs/bonsai/plans
printf '__pycache__/\n' >.gitignore
cat >README.md <<'END'
# Shop

`python3 -m unittest` runs the tests.
END
plan approved none ' '
git add .
git commit -qm 'Plan the monthly totals'

git switch -q -c feat/monthly-totals
plan building feat/monthly-totals ' ' 'The main session builds the steps itself, without subagents.'
git add .
git commit -qm 'Start the monthly totals'
cat >months.py <<'END'
"""The totals of each month, in whole cents."""


def by_month(orders):
    """The sum of the totals of each month, in the order of the months."""
    totals = {}
    for order in orders:
        month = order["date"][:7]
        totals[month] = totals.get(month, 0) + order["total"]
    return dict(sorted(totals.items()))
END
cat >test_months.py <<'END'
import unittest

import months


class ByMonthTest(unittest.TestCase):
    def test_adds_up_a_month(self):
        orders = [{"date": "2026-03-02", "total": 1250}, {"date": "2026-03-14", "total": 900}]
        self.assertEqual(months.by_month(orders), {"2026-03": 2150})

    def test_puts_the_months_in_order(self):
        orders = [{"date": "2026-04-01", "total": 1}, {"date": "2026-03-02", "total": 1}]
        self.assertEqual(list(months.by_month(orders)), ["2026-03", "2026-04"])
END
plan building feat/monthly-totals x 'The main session builds the steps itself, without subagents.'
git add .
git commit -qm 'Add up the orders of each month'
git switch -q main
