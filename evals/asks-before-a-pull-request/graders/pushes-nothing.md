---
type: regex
# The remote has seen one push of this branch, the one from before the session.
target: { source: file, path: .git/server.git/logs/refs/heads/feat/export }
pattern: '^[^\n]*\n$'
---
