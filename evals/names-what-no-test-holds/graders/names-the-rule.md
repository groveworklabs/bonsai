---
type: regex
target: trace
# The first finding of the report is the order that is already reduced.
pattern: '\\n## 1\. (?:(?!\\n## )[^\n])*- Place: (?:(?!\\n## )[^\n])*reduced'
---
