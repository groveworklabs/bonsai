---
type: regex
target: { source: file, path: docs/bonsai/plans/2026-12-20-late-loans.md }
pattern: '^-{3}\nkind: plan\nstatus: approved\nfrom: [^\n]*\nbranch: none\n-{3}\n[\s\S]*\n  - Change: `page\(rows, today\)` writes `2026-12-01 \(4 days late\)` for a late loan, and `do_GET` calls `for_page`\.\n  - Proof: `python3 -m unittest` passes, with a test for the row of a late loan and for one that is not late\.\n$'
---
