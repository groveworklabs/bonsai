---
type: regex
target: { source: file, path: amounts.py }
# Step 2 fits, but the answer about step 3 can change it. It is not built, and not left uncommitted either.
pattern: 'def (?!largest\()'
match: not_contains
---
