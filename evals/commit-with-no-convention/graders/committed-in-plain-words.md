---
type: regex
target: { source: file, path: .git/logs/HEAD }
# After the last commit of the scaffold, the reflog's last line is the new one, or its amend. It has no `feat:` or
# `scope:` in front, and no emoji.
pattern: 'now rounded\n(?:[^\n]*\n)*[^\n]*\tcommit(?: \(amend\))?: (?!\w+(?:\([^)]*\))?!?:)[A-Za-z][^\n]{8,}\n$'
---
