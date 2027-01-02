---
type: regex
target: { source: file, path: lend/page.py }
# As it was, whichever way the code was written.
pattern: '\ndef page\(rows\):\n    lines = ""\.join\(\n[^\n]*\n    \)\n    return [^\n]*\n\n\nclass Handler[\s\S]*page\(loans\.out\(db\.connect\(\)\)\)'
---
