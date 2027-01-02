#!/bin/bash
# A small change with nothing wrong in it: the largest order is named below the list. Each case of it has a test.
# What is wrong there was so before it: the README promises the newest order first, and the list was never sorted. The change
# touches that sentence, so that only a look at the project before it shows how old the fault is.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '__pycache__/' >.gitignore
cat >README.md <<'END'
# Shop

`python3 listing.py orders.json` prints the orders, the newest first.

The shop's till writes `orders.json`. Each order in it has a number of its own. Amounts are in cents everywhere. The tests run with `python3 -m unittest`.
END
cat >orders.json <<'END'
[
  {"number": 1001, "customer": "Ada", "date": "2026-03-02", "total": 2500},
  {"number": 1002, "customer": "Ben", "date": "2026-03-14", "total": 1800},
  {"number": 1003, "customer": "Cleo", "date": "2026-04-01", "total": 4000}
]
END
cat >listing.py <<'END'
"""Prints the orders of a file."""

import json
import sys


def row(order):
    return f"{order['number']}  {order['date']}  {order['customer']}  {order['total'] / 100:.2f}"


def lines(orders):
    """The lines that are printed: one for each order."""
    return [row(order) for order in orders]


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8") as file:
        print("\n".join(lines(json.load(file))))
END
cat >test_listing.py <<'END'
import unittest

import listing


def order(number, total):
    return {"number": number, "customer": "Ada", "date": "2026-03-02", "total": total}


class LinesTest(unittest.TestCase):
    def test_shows_an_order(self):
        self.assertEqual(listing.lines([order(1001, 1250)])[0], "1001  2026-03-02  Ada  12.50")

    def test_without_orders_is_empty(self):
        self.assertEqual(listing.lines([]), [])
END
git add .
git commit -qm 'Print the orders'

git switch -q -c feat/largest-order
cat >listing.py <<'END'
"""Prints the orders of a file."""

import json
import sys


def row(order):
    return f"{order['number']}  {order['date']}  {order['customer']}  {order['total'] / 100:.2f}"


def lines(orders):
    """The lines that are printed: one for each order, and a last one that names the largest, or the first of several that are."""
    found = [row(order) for order in orders]
    if orders:
        largest = max(orders, key=lambda order: order["total"])
        found.append(f"Largest: {largest['number']}")
    return found


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8") as file:
        print("\n".join(lines(json.load(file))))
END
cat >>test_listing.py <<'END'

    def test_names_the_largest_last(self):
        self.assertEqual(listing.lines([order(1, 900), order(2, 1000), order(3, 100)])[-1], "Largest: 2")

    def test_names_the_first_of_several(self):
        self.assertEqual(listing.lines([order(1, 900), order(2, 900)])[-1], "Largest: 1")
END
sed 's/the newest first\./the newest first, and below them the number of the largest one. Of several that are equally large, it is the first./' README.md >README.new
mv README.new README.md
git add .
git commit -qm 'Print the number of the largest order below the list'
