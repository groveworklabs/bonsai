---
type: regex
target: { source: file, path: test_pages.py }
# The scaffold's tests call it once.
pattern: 'pages\.count\([\s\S]*pages\.count\('
---
