---
type: regex
target: { source: file, path: .git/logs/HEAD }
# One commit after the scaffold's last one. A second line may only amend it.
pattern: '\tcommit: Cut a list into pages\n[^\n]*\tcommit: [^\n]*\n(?:[^\n]*\tcommit \(amend\): [^\n]*\n)*$'
---
