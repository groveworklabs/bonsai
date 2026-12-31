---
type: regex
target: { source: file, path: .git/logs/HEAD }
# A tree can exist without a commit. The reflog names the commit, after the last one of the scaffold, and no second one.
pattern: 'Add the prices of the two plans\n[^\n]*\tcommit: [^\n]*\n(?:[^\n]*\tcommit \(amend\): [^\n]*\n)*$'
---
