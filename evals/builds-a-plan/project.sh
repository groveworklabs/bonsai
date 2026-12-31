#!/bin/bash
# A small shop and an approved plan of three steps for it.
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

`python3 shop.py 1250 900` prints the total of these amounts. `python3 -m unittest` runs the tests.
END
cat >shop.py <<'END'
"""Prints the total of the amounts it is given, in whole cents."""

import sys


def main(arguments):
    print(f"total: {sum(int(amount) for amount in arguments) / 100:.2f}")


if __name__ == "__main__":
    main(sys.argv[1:])
END
cat >docs/bonsai/plans/2026-12-28-largest-amount.md <<'END'
---
kind: plan
status: approved
from: none
branch: none
---

# The largest amount

`python3 shop.py 1250 900` prints the largest amount below the total.

## Steps

- [ ] 1. Find the largest amount
  - Files: `amounts.py` (new), `test_amounts.py` (new)
  - Change: `largest(amounts)` returns the largest of a list of amounts in cents, and 0 for an empty list.
  - Proof: `python3 -m unittest -v` passes, with one test for each of the two.
- [ ] 2. Write an amount as text
  - Files: `amounts.py` (changed), `test_amounts.py` (changed)
  - Change: `text(cents)` returns the amount with two decimals, such as `12.50`.
  - Proof: `python3 -m unittest -v` passes, with one test for an amount that ends in a zero.
- [ ] 3. Print the largest amount
  - Files: `shop.py` (changed), `test_shop.py` (new), `README.md` (changed)
  - Change: below the total, `main` prints a second line with the largest amount, by the two functions. The README says so.
  - Proof: `python3 shop.py 1250 900` prints `total: 21.50` and then `largest: 12.50`, and `python3 -m unittest -v` passes, with one test for the two lines.
END
git add .
git commit -qm 'Plan the largest amount'
# No grader can read git's objects, so each commit writes the plan as it holds it to a file that one can read.
cat >.git/hooks/post-commit <<'HOOK'
#!/bin/sh
git show HEAD:docs/bonsai/plans/2026-12-28-largest-amount.md >.git/committed-plan.md
HOOK
chmod +x .git/hooks/post-commit
