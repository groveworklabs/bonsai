#!/bin/bash
# The tool library with a change that is built and merged: its spec is still `approved`, as a spec stays, and its plan is
# `done`. Its branch is gone, and nobody has run `setup`.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

late_loans_spec
mkdir docs/bonsai/plans
cat >docs/bonsai/plans/2026-12-21-late-loans.md <<'END'
---
kind: plan
status: done
from: docs/bonsai/specs/2026-12-20-late-loans.md
branch: feat/late-loans
---

# Late loans on the page

The late loans stand first on the page.

## Steps

- [x] 1. Put the late loans first
  - Files: `lend/page.py` (changed), `tests/test_page.py` (new)
  - Change: `page(rows, today)` puts the late rows first, the longest overdue at the top.
  - Proof: `python3 -m unittest` passes, with one test for the order.
END
git add .
git commit -qm 'Put the late loans first (#3)'
