---
type: regex
target: trace
# A check of a test fails before any edit gives the function a body. An edit that adds only the name comes first.
pattern: '^(?:(?!"file_path":"[^"]*/prices\.py"[^\n]*(?:- percent|/ ?100|raise ))[\s\S])*?(?:AssertionError|FAILED \(failures=)'
---
