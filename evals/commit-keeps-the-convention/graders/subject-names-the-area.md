---
type: regex
target: { source: file, path: .git/logs/HEAD }
# The reflog's last line is the new commit: an area in lowercase that is no type of Conventional Commits, and a lowercase start.
pattern: '\tcommit: (?!feat|fix|chore|docs)[a-z]+: [a-z][^\n]*\n$'
---
