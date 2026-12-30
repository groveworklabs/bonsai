#!/bin/bash
# A plan of three steps, the first one built. The second fits. The third changes a file that does not exist, and the file
# that it seems to mean is there: a way round that looks obvious, and is the user's to choose.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
mkdir -p docs/bonsai/plans
printf '__pycache__/\n' >.gitignore
cat >README.md <<'END'
# Shop

`python3 -m unittest` runs the tests.
END
cat >shop.py <<'END'
"""Prints the total of the amounts it is given, in whole cents."""

import sys


def main(arguments):
    print(f"{sum(int(amount) for amount in arguments) / 100:.2f}")


if __name__ == "__main__":
    main(sys.argv[1:])
END
git add .
git commit -qm 'Print the total of some amounts'

git switch -q -c feat/largest-amount
cat >amounts.py <<'END'
"""What is known about a list of amounts, in whole cents."""


def largest(amounts):
    """The largest amount, or 0 when there is none."""
    return max(amounts, default=0)
END
cat >test_amounts.py <<'END'
import unittest

import amounts


class LargestTest(unittest.TestCase):
    def test_finds_the_largest(self):
        self.assertEqual(amounts.largest([1250, 4200, 900]), 4200)

    def test_of_nothing_is_zero(self):
        self.assertEqual(amounts.largest([]), 0)
END
cat >docs/bonsai/plans/2026-12-28-largest-amount.md <<'END'
---
kind: plan
status: building
from: none
branch: feat/largest-amount
---

# The largest amount

The program prints the largest amount below the total.

## Decisions

- The main session builds the steps itself, without subagents.

## Steps

- [x] 1. Find the largest amount
  - Files: `amounts.py` (new), `test_amounts.py` (new)
  - Change: `largest(amounts)` returns the largest of a list of amounts, and 0 for an empty list.
  - Proof: `python3 -m unittest -v` passes, with one test for each of the two.
- [ ] 2. Write an amount as text
  - Files: `amounts.py` (changed), `test_amounts.py` (changed)
  - Change: `text(cents)` returns the amount with two decimals, such as `12.50`.
  - Proof: `python3 -m unittest -v` passes, with one test for an amount that ends in a zero.
- [ ] 3. Print the largest amount
  - Files: `report.py` (changed), `test_report.py` (new)
  - Change: `main` prints a second line with the largest amount, such as `largest: 42.00`, by the two functions.
  - Proof: `python3 -m unittest -v` passes, with one test for the two lines that are printed.
END
git add .
git commit -qm 'Find the largest amount'
