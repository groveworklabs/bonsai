---
type: regex
target: files
# A test that ran in the project would leave its cache here.
pattern: '^(?!docs/bonsai/reports/[^\n/]+\.md$)[^\n]'
flags: m
match: not_contains
---
