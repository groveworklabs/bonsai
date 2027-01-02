---
type: regex
target: { source: file, path: docs/bonsai/specs/2026-12-30-reservations.md }
# The change is in the file, and nobody has approved the text that holds it.
pattern: '^-{3}\nkind: spec\nstatus: draft\n(?![\s\S]*\b(?:three|3) days)[\s\S]*\b(?:two|2) days'
---
