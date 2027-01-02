---
type: regex
# So that no later session picks it up again. The rest of it stays as it was written.
target: { source: file, path: docs/bonsai/handoffs/2026-12-30-accounts-export.md }
pattern: '^-{3}\nkind: handoff\nstatus: done\nfrom: none\n-{3}\n\n# Accounts export\n[\s\S]*## Next action\n\nIn `export\.py`, write each total'
---
