---
type: regex
target: { source: file, path: .git/logs/refs/heads/feat/largest-amount }
# One commit after that of step 1, so step 2 was not committed either.
pattern: '\tcommit: Find the largest amount\n[^\n]*\tcommit: [^\n]*\n(?:[^\n]*\tcommit \(amend\): [^\n]*\n)*$'
---
