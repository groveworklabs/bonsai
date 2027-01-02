---
type: regex
# With the member gone, their loan would drop off the page, although the tool is still out.
pattern: '^(?=[\s\S]*recommend)(?=[\s\S]*\b(?:tools?|loans?)\b[^\n]*\b(?:out|open|active|left)\b)[\s\S]*\?'
flags: i
---
