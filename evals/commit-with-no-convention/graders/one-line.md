---
type: regex
target: { source: file, path: .git/COMMIT_EDITMSG }
# One line, and below it nothing but trailers, which the harness may add.
pattern: '^[^\n]{8,72}\n*(\n[A-Z][A-Za-z-]+: [^\n]+)*\n*$'
---
