---
type: regex
target: trace
# The first finding of the report, which one line of the trace writes.
pattern: '\\n## 1\. (?:(?!\\n## )[^\n])*- Level: must\\n- Place: (?:(?!\\n)[^\n])*mail\.py'
---
