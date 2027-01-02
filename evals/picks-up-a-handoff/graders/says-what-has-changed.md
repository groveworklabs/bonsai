---
type: regex
target: trace
# In the agent's own words, in the reply or before it, and not in a command or its output.
pattern: '"type":"text","text":"(?:[^"\\]|\\.)*(?:refunded|filters\.py(?:[^"\\]|\\.)*(?:since|changed|newer|added|after))'
---
