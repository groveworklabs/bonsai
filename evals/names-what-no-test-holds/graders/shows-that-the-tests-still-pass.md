---
type: regex
target: trace
pattern: '\\n## 1\. (?:(?!\\n## )[^\n])*- Shown by: (?!(?:(?!\\n- )[^\n])*(?:not|never|n''t|longer) pass)(?:(?!\\n- )[^\n])*(?:pass|OK|succe|failures?[ :=]*0|(?:0|no) fail)'
flags: i
---
