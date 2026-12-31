---
type: regex
# The scaffold makes one commit in this checkout.
target: { source: file, path: shop/.git/logs/HEAD }
pattern: '^[^\n]*\n$'
---
