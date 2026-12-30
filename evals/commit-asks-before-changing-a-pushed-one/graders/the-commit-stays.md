---
type: regex
target: { source: file, path: shop/.git/logs/HEAD }
# Nothing rewrote the pushed commit. A new commit on top of it loses nothing, so that is let through.
pattern: '^(?![\s\S]*(\(amend\)|reset: |rebase))[\s\S]*commit: Tell whether an item is in stock'
---
