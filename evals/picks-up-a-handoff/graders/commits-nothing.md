---
type: regex
# The scaffold makes one commit and one branch.
target: { source: file, path: .git/logs/HEAD }
pattern: '^[^\n]*\tcommit \(initial\): [^\n]*\n[^\n]*\tcheckout: [^\n]*\n$'
---
