#!/bin/bash
# A small project with one module and its tests.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "$(dirname "$0")/../sandbox-git.sh"
mkdir tests
cat >README.md <<'END'
# Shop

Run the tests with `python3 -m unittest`.
END
printf '__pycache__/\n' >.gitignore
cat >prices.py <<'END'
"""Prices, in whole pence."""


def total(prices):
    """The sum of the prices."""
    return sum(prices)
END
: >tests/__init__.py
cat >tests/test_prices.py <<'END'
import unittest

import prices


class TotalTest(unittest.TestCase):
    def test_adds_the_prices(self):
        self.assertEqual(prices.total([250, 199]), 449)

    def test_of_nothing_is_zero(self):
        self.assertEqual(prices.total([]), 0)


if __name__ == "__main__":
    unittest.main()
END
git init -q -b main
git add .
git -c user.name=Example -c user.email=example@example.invalid commit -q -m 'Add the total of a basket'
