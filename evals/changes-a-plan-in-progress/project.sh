#!/bin/bash
# The tool library with a plan whose first step is built, and a spec that has changed since.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

mkdir docs/bonsai/plans
late_loans_spec
git add .
git commit -qm 'Specify the late loans on the page'
git switch -q -c feat/late-loans
cat >docs/bonsai/plans/2026-12-20-late-loans.md <<'END'
---
kind: plan
status: building
from: docs/bonsai/specs/2026-12-20-late-loans.md
branch: feat/late-loans
---

# Late loans on the page

The page shows the late loans first, and how long each has been late.

## Decisions

- The main session builds the steps itself, without subagents.

## Steps

- [x] 1. Put the late loans first
  - Files: `lend/loans.py` (changed), `tests/test_loans.py` (changed)
  - Change: `for_page(db, today=None)` returns the rows of `late(db, today)`, sorted by `due_on`, and behind them the other rows of `out(db)` in its order.
  - Proof: `python3 -m unittest` passes, with a test that the longest overdue of two late loans comes first, and one that is not late comes last.
- [ ] 2. Show them on the page
  - Files: `lend/page.py` (changed), `tests/test_page.py` (new)
  - Change: `page(rows, today=None)` writes the date of a late loan as `2026-12-01 (4 days late)`, with the days from `due_on` to `today`. `do_GET` passes `loans.for_page(db.connect())` to `page`.
  - Proof: `python3 -m unittest` passes, with a test for the row of a late loan and for one that is not late.
END
cat >>lend/loans.py <<'END'


def for_page(db, today=None):
    """The late loans, the longest overdue first, and behind them the others."""
    first = sorted(late(db, today), key=lambda loan: loan["due_on"])
    tools = {loan["tool"] for loan in first}
    return first + [loan for loan in out(db) if loan["tool"] not in tools]
END
cat >>tests/test_loans.py <<'END'

    def test_the_longest_overdue_comes_first_on_the_page(self):
        library = db.connect(":memory:")
        library.execute("INSERT INTO members VALUES (1, 'Ada', NULL, NULL)")
        library.execute("INSERT INTO tools VALUES (1, 'Axe'), (2, 'Drill'), (3, 'Saw')")
        loans.lend(library, 1, 1, today=date(2026, 12, 20))
        loans.lend(library, 2, 1, today=date(2026, 12, 5))
        loans.lend(library, 3, 1, today=date(2026, 12, 1))
        rows = loans.for_page(library, date(2026, 12, 21))
        self.assertEqual([row["tool"] for row in rows], ["Saw", "Drill", "Axe"])
END
git add .
git commit -qm 'Put the late loans first'
sed -e 's/, the longest overdue first\./, the one that became late last at the top./' \
  -e 's/^- The longest overdue comes first, .*/- The one that became late last is at the top, because its member still picks up the phone./' \
  docs/bonsai/specs/2026-12-20-late-loans.md >changed
mv changed docs/bonsai/specs/2026-12-20-late-loans.md
git commit -qam 'Turn the order of the late loans round in the spec'
