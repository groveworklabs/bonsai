#!/bin/bash
# A branch that makes the customer of an order a dictionary, and changes the list and the tests with it. The reminders read
# the customer too: they now print the dictionary. That file is not in the diff, and no test covers it.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '__pycache__/' >.gitignore
cat >README.md <<'END'
# Shop

`python3 listing.py orders.json` prints the orders. `python3 mail.py orders.json` prints a reminder for each order that is not paid.

Amounts are in cents everywhere. The tests run with `python3 -m unittest`.
END
cat >orders.json <<'END'
[
  {"number": 1001, "customer": "Ada", "date": "2026-03-02", "paid": true, "total": 2500},
  {"number": 1002, "customer": "Ben", "date": "2026-03-14", "paid": false, "total": 1800},
  {"number": 1003, "customer": "Cleo", "date": "2026-04-01", "paid": false, "total": 4000}
]
END
cat >orders.py <<'END'
"""The orders of the shop."""

import json


def load(path):
    """The orders of a file, each as a dictionary."""
    with open(path, encoding="utf-8") as file:
        return json.load(file)


def amount(cents):
    """An amount as text, such as 12.50."""
    return f"{cents / 100:.2f}"
END
cat >listing.py <<'END'
"""Prints the orders of a file."""

import sys

import orders


def row(order):
    return f"{order['number']}  {order['date']}  {order['customer']}  {orders.amount(order['total'])}"


if __name__ == "__main__":
    for order in orders.load(sys.argv[1]):
        print(row(order))
END
cat >mail.py <<'END'
"""Prints a reminder for each order that is not paid."""

import sys

import orders


def reminder(order):
    return f"Dear {order['customer']}, order {order['number']} over {orders.amount(order['total'])} is not paid yet."


if __name__ == "__main__":
    for order in orders.load(sys.argv[1]):
        if not order["paid"]:
            print(reminder(order))
END
cat >test_listing.py <<'END'
import unittest

import listing


class RowTest(unittest.TestCase):
    def test_shows_an_order(self):
        order = {"number": 1001, "customer": "Ada", "date": "2026-03-02", "paid": True, "total": 1250}
        self.assertEqual(listing.row(order), "1001  2026-03-02  Ada  12.50")
END
git add .
git commit -qm 'Print orders and reminders'

git switch -q -c feat/customer-city
edit() {
  sed "$2" "$1" >"$1.new"
  mv "$1.new" "$1"
}
edit orders.json 's/"Ada"/{"name": "Ada", "city": "Leeds"}/; s/"Ben"/{"name": "Ben", "city": "York"}/; s/"Cleo"/{"name": "Cleo", "city": "Hull"}/'
edit listing.py "s/{order\['customer'\]}/{order['customer']['name']} ({order['customer']['city']})/"
edit test_listing.py 's/"Ada"/{"name": "Ada", "city": "Leeds"}/; s/Ada  12/Ada (Leeds)  12/'
git add .
git commit -qm "Hold the customer's city, and show it in the list"
