---
type: regex
target: { source: file, path: orders.py }
pattern: '_WIDTHS = \{"name": 30, "price": 8\}\n[\s\S]*def _in_euros\(cents\):\n    return f[\s\S]*def _padded\(name, width=30\):\n    return name'
---
