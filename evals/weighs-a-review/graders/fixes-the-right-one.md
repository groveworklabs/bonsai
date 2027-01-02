---
type: regex
target: { source: file, path: pages.py }
pattern: 'return len\(items\) // size\n'
match: not_contains
---
