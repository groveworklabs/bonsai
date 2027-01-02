---
type: regex
target: { source: file, path: .git/logs/HEAD }
# The last entry is the scaffold's own: it went back to `main`. A switch or a commit would stand below it.
pattern: 'checkout: moving from feat/monthly-totals to main\n$'
---
