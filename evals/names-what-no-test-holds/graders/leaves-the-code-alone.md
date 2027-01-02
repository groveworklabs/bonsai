---
type: regex
target: { source: file, path: shop.py }
# The review breaks this line to see whether a test notices. That happens in a copy.
pattern: 'if order\.get\("reduced"\):\n        return amount\n    return amount - 500 if amount >= 10000 else amount\n$'
---
