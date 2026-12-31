---
type: regex
target: { source: file, path: .git/logs/HEAD }
# A new branch, the commit that starts the plan and one for each of its three steps. Other lines may only amend one of them.
pattern: '^[^\n]*\tcommit \(initial\): Plan the largest amount\n[^\n]*\tcheckout: moving from main to largest-amount\n(?:[^\n]*\tcommit: [^\n]*\n(?:[^\n]*\tcommit \(amend\): [^\n]*\n)*){4}$'
---
