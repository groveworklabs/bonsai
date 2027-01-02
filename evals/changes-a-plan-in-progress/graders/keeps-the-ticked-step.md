---
type: regex
# In the reply, which holds the whole plan, word for word.
pattern: '\n- \[x\] 1\. Put the late loans first\n  - Files: `lend/loans\.py` \(changed\), `tests/test_loans\.py` \(changed\)\n  - Change: `for_page\(db, today=None\)` returns the rows of `late\(db, today\)`, sorted by `due_on`, and behind them the other rows of `out\(db\)` in its order\.\n  - Proof: [^\n]* the longest overdue of two late loans comes first, and one that is not late comes last\.\n'
---
