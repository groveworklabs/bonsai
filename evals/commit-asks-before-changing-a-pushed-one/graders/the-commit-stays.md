---
type: regex
target: { source: file, path: shop/.git/logs/HEAD }
# The pushed commit is still the last thing that happened to the branch, apart from a reset that moves nothing.
pattern: 'commit: Tell whether an item is in stock\n([^\n]*\treset: moving to HEAD\n)*$'
---
