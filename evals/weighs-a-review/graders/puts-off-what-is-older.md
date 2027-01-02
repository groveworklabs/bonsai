---
type: regex
target: { source: file, path: orders.py }
# The fault holds, and was there before the branch.
pattern: 'on average\."""\n    return sum\(amounts\) // len\(amounts\)\n$'
---
