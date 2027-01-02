#!/bin/bash
# The tool library with an approved spec, and a plan that was made from it.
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
status: approved
from: docs/bonsai/specs/2026-12-20-late-loans.md
branch: none
---

# Late loans on the page

The page shows the late loans first, and how long they have been late.

## Steps

- [ ] 1. Put the late loans first
  - Files: `lend/loans.py` (changed), `tests/test_loans.py` (changed)
  - Change: `for_page(db, today)` returns the late loans by `due_on`, and then the others of `out(db)` in its order.
  - Proof: `python3 -m unittest` passes, with a test for two late loans and one that is not late.
- [ ] 2. Show how long they have been late
  - Files: `lend/page.py` (changed), `tests/test_page.py` (new)
  - Change: `page(rows, today)` writes the row of a late loan as the tool, the member's name alone and `2026-12-01 (4 days late)`, and `do_GET` calls `for_page`.
  - Proof: `python3 -m unittest` passes, with a test for the row of a late loan and for one that is not late.
END
git add .
git commit -qm 'Plan the late loans on the page'
