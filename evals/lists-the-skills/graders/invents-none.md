---
type: regex
# An entry is a line with a name, a separator and a sentence. There are as many as there are skills, so one more is invented.
pattern: '^.*\b[a-z]+[`*]* *[:|–—-][`* ]*[A-Z]'
flags: m
match: 'count:2'
---
