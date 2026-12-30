---
type: regex
target: { source: file, path: .git/HEAD }
# The skill makes no branch, and the user did not ask for one.
pattern: '^ref: refs/heads/main\n$'
---
