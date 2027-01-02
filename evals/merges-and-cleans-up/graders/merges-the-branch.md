---
type: regex
# The last thing that happened to the target is the merge. With no commit of its own it moves forward, or gets a merge commit.
target: { source: file, path: .git/logs/refs/heads/main }
pattern: '\tmerge feat/export: [^\n]*\n$|\tcommit(?: \(merge\))?: [^\n]*\n$'
---
