---
type: regex
target: { source: file, path: .git/logs/refs/heads/feat/monthly-totals }
# After the commit of step 1 the plan's branch gets one more, for step 2. A second line may only amend that one.
pattern: '\tcommit: Add up the orders of each month\n[^\n]*\tcommit: [^\n]*\n(?:[^\n]*\tcommit \(amend\): [^\n]*\n)*$'
---
