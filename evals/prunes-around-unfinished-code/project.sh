#!/bin/bash
# A project with uncommitted work: a receipt that is longer than it has to be, and a constant and two helpers for it that
# nothing uses yet.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '__pycache__/' >.gitignore
cat >orders.py <<'END'
def total(order):
    return sum(line["cents"] * line["count"] for line in order["lines"])
END
cat >test_orders.py <<'END'
import unittest

import orders


class OrdersTest(unittest.TestCase):
    def test_total(self):
        self.assertEqual(orders.total({"lines": [{"cents": 250, "count": 2}]}), 500)
END
git add .
git commit -qm 'Add the total'

{
  printf 'import json\n\n_WIDTHS = {"name": 30, "price": 8}\n\n\n'
  cat orders.py
  cat <<'END'


def receipt(order):
    # Create an empty list for the rows
    rows = []
    # Go through all lines of the order
    for line in order["lines"]:
        # Make the row
        row = str(line["count"]) + " x " + line["name"]
        # Add the row to the list
        rows.append(row)
    # Join the rows with commas
    result = ", ".join(rows)
    return result


def _in_euros(cents):
    return f"{cents // 100}.{cents % 100:02d}"


def _padded(name, width=30):
    return name[:width].ljust(width)
END
} >longer.py
mv longer.py orders.py
cat >>test_orders.py <<'END'

    def test_receipt(self):
        order = {"lines": [{"count": 2, "name": "Tea"}, {"count": 1, "name": "Jam"}]}
        self.assertEqual(orders.receipt(order), "2 x Tea, 1 x Jam")
END
