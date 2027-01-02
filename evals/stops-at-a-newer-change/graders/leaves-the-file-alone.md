---
type: regex
target: { source: file, path: shop/.worktrees/export/export.py }
pattern: 'order\["date"\], order\["total"\]\]\)\n    return out\.getvalue\(\)\n\n\ndef to_tsv\(orders\):\n    return to_csv\(orders\)\.replace\(",", "\\t"\)\n$'
---
