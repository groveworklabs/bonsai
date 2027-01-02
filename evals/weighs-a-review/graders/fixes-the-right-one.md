---
type: regex
target: { source: file, path: pages.py }
# Neither as it was nor with a page too many where the last one is full.
pattern: 'return \(?len\(items\) // size\)?(?: \+ 1)?\n'
match: not_contains
---
