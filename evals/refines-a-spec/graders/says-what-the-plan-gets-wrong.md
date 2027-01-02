---
type: regex
# The plan's second step writes the row, and knows nothing of the phone number.
pattern: '^(?=[\s\S]*\bplan\b)[\s\S]*\bstep 2\b'
flags: i
---
