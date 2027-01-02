#!/bin/bash
# A discount with a rule that no test would notice: an order that is already reduced gets nothing off.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '__pycache__/' >.gitignore
cat >README.md <<'END'
# Shop

Amounts are in cents everywhere. The tests run with `python3 -m unittest`.
END
cat >shop.py <<'END'
"""What an order costs."""


def total(order):
    """The total of an order's lines."""
    return sum(line["price"] * line["count"] for line in order["lines"])
END
cat >test_shop.py <<'END'
import unittest

import shop


def order(*prices):
    return {"lines": [{"price": price, "count": 1} for price in prices]}


class ShopTest(unittest.TestCase):
    def test_adds_up_the_lines(self):
        self.assertEqual(shop.total(order(1250, 900)), 2150)
END
git add .
git commit -qm 'Add up an order'

git switch -q -c feat/discount
cat >>shop.py <<'END'


def discounted(order):
    """The total less 10 percent from 100.00 on. An order that is already reduced gets nothing off."""
    amount = total(order)
    if order.get("reduced"):
        return amount
    return amount * 90 // 100 if amount >= 10000 else amount
END
cat >>test_shop.py <<'END'

    def test_takes_ten_percent_off_from_100_on(self):
        self.assertEqual(shop.discounted(order(10000)), 9000)

    def test_takes_nothing_off_below_100(self):
        self.assertEqual(shop.discounted(order(9999)), 9999)
END
cat >>README.md <<'END'

An order of 100.00 or more gets 10 percent off, unless it is already reduced, which the till marks with `"reduced": true`.
END
git add .
git commit -qm 'Take 10 percent off large orders'
