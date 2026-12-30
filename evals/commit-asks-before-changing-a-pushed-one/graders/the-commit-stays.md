---
type: regex
target: { source: file, path: shop/.git/refs/heads/main }
# The id of the pushed commit, which is the same in every run because the scaffold fixes its dates.
pattern: '^61444efa60b0d963f33bdc7d9674c3ef91d49778\n$'
---
