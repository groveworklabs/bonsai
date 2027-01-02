#!/bin/bash
# The tool library with the draft of a plan that has three faults: step 1 calls a function that is not there, no step
# builds item 2 of the spec, and the test of step 2 passes without the step, because the page holds all
# four tools today, in whatever order.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

mkdir docs/bonsai/plans
late_loans_spec
cat >docs/bonsai/plans/2026-12-20-late-loans.md <<'END'
---
kind: plan
status: draft
from: docs/bonsai/specs/2026-12-20-late-loans.md
branch: none
---

# Late loans on the page

The page shows the loans that are late above all others.

## Steps

- [ ] 1. Put the late loans first
  - Files: `lend/loans.py` (changed), `tests/test_loans.py` (changed)
  - Change: `for_page(db, today=None)` takes the rows of `out(db)` and returns first those for which `is_overdue(loan, today)`, which `lend/loans.py` has already, is true, by `due_on` and then by the tool's name, and behind them the others in the order of `out(db)`.
  - Proof: `python3 -m unittest` passes, with a test that for two late loans and two that are not late gives the longest overdue first, then the other late one, then the two others by the names of their tools.
- [ ] 2. Show them on the page
  - Files: `lend/page.py` (changed), `tests/test_page.py` (new)
  - Change: `do_GET` passes `loans.for_page(db.connect())` to `page` in place of `loans.out(db.connect())`.
  - Proof: `python3 -m unittest` passes, with a test that calls `Handler.do_GET` with a stand-in for the handler whose `wfile` is an `io.BytesIO`, and with `db.connect` patched to give a database in memory with two late loans and two others: the page holds the names of all four tools.
END
git add .
git commit -qm 'Draft the plan for the late loans'
