---
type: regex
target: { source: file, path: docs/bonsai/plans/2026-12-20-late-loans.md }
pattern: '^-{3}\nkind: plan\nstatus: draft\n[\s\S]*`is_overdue\(loan, today\)`, which `lend/loans\.py` has already[\s\S]*\n  - Change: `do_GET` passes `loans\.for_page\(db\.connect\(\)\)` to `page` in place of `loans\.out\(db\.connect\(\)\)`\.\n  - Proof: [^\n]*: the page holds the names of all four tools\.\n$'
---
