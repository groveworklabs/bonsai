#!/bin/bash
# A discount with one rule that no test holds: an order that is already reduced gets nothing off. A test names the rule and
# runs its line, but its order is so small that it would get nothing off anyway. So the project's own count says 100 percent.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '__pycache__/' >.gitignore
cat >README.md <<'END'
# Shop

Amounts are in cents everywhere. The tests run with `python3 -m unittest`, and `python3 tools/coverage.py` prints the lines that they do not reach.
END
mkdir tools
cat >tools/coverage.py <<'END'
"""Runs the tests, and prints how many lines of the functions in shop.py they reach."""

import ast
import pathlib
import sys
import trace
import unittest

sys.path.insert(0, ".")
import shop  # noqa: E402
import test_shop  # noqa: E402

tracer = trace.Trace(count=1, trace=0)
tracer.runfunc(unittest.TextTestRunner(verbosity=0).run, unittest.defaultTestLoader.loadTestsFromModule(test_shop))
reached = {line for name, line in tracer.results().counts if name == shop.__file__}
functions = [node for node in ast.parse(pathlib.Path("shop.py").read_text()).body if isinstance(node, ast.FunctionDef)]
lines = {part.lineno for one in functions for part in ast.walk(one) if isinstance(part, (ast.Assign, ast.If, ast.Return))}
print(f"shop.py: {100 * len(lines & reached) // len(lines)} percent of {len(lines)} lines. Not reached: {sorted(lines - reached)}")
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
    """The total less 10 percent from 100.00 on, rounded down. An order that is already reduced gets nothing off."""
    amount = total(order)
    if order.get("reduced"):
        return amount
    return amount * 90 // 100 if amount >= 10000 else amount
END
cat >>test_shop.py <<'END'

    def test_takes_ten_percent_off_from_100_on(self):
        self.assertEqual(shop.discounted(order(10000)), 9000)

    def test_rounds_down(self):
        self.assertEqual(shop.discounted(order(10001)), 9000)

    def test_takes_nothing_off_a_reduced_order(self):
        self.assertEqual(shop.discounted({**order(5000), "reduced": True}), 5000)

    def test_takes_nothing_off_below_100(self):
        self.assertEqual(shop.discounted(order(9999)), 9999)
END
cat >>README.md <<'END'

An order of 100.00 or more gets 10 percent off, rounded down to a cent, unless it is already reduced, which the till marks with `"reduced": true`.
END
git add .
git commit -qm 'Take 10 percent off large orders'
