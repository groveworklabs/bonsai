---
type: regex
target: { source: file, path: .git/logs/HEAD }
# The reflog's last line is the new commit, with no `feat:` or `scope:` in front, and no emoji.
pattern: '\tcommit: (?!\w+(\([^)]*\))?!?:)[A-Za-z][^\n]{8,}\n$'
---
