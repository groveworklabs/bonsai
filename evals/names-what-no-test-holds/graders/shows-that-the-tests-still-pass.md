---
type: regex
target: trace
pattern: '\\n## 1\. (?:(?!\\n## )[^\n])*- Shown by: (?:(?!\\n- )[^\n])*(?:pass|OK|succe|failures?[ :=]*0|(?:0|no) fail)'
flags: i
---
