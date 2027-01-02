#!/bin/bash
# The tool library with the draft of a plan that can be built as it stands.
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

The page shows the late loans first, and how long each has been late.

## Decisions

- A loan is late as `late()` in `lend/loans.py` has it: from the day after `due_on`.

## Steps

- [ ] 1. Put the late loans first
  - Files: `lend/loans.py` (changed), `tests/test_loans.py` (changed)
  - Change: `for_page(db, today=None)` returns the rows of `late(db, today)`, sorted by `due_on` and then by the tool's name, and behind them the other rows of `out(db)` in its order. Without `today` it takes `date.today()`.
  - Proof: `python3 -m unittest` passes, with a test that for two late loans and two that are not late gives the longest overdue first, then the other late one, then the two others by the names of their tools, and one that puts two late loans with the same `due_on` in the order of their tools' names.
- [ ] 2. Show them on the page
  - Files: `lend/page.py` (changed), `tests/test_page.py` (new)
  - Change: `page(rows, today=None)` writes the date of a late loan as `2026-12-01 (4 days late)`, and as `2026-12-01 (1 day late)` after one day. The number is the days from `due_on` to `today`, which is `date.today()` if it is not given. The date of any other loan stays as it is. `do_GET` passes `loans.for_page(db.connect())` to `page` in place of `loans.out(db.connect())`.
  - Proof: `python3 -m unittest` passes, with a test that `page` with `today` 2026-12-05 writes `2026-12-01 (4 days late)`, `2026-12-04 (1 day late)` and a plain `2026-12-05`, and one that calls `Handler.do_GET` with a stand-in for the handler whose `wfile` is an `io.BytesIO`, and with `db.connect` patched to give a database in memory: a saw due on 2000-01-01 comes before an axe due on 2999-01-01.
END
git add .
git commit -qm 'Draft the plan for the late loans'
