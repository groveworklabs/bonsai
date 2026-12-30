---
# A shell call that runs the tests stands before the first edit.
type: regex
target: trace
pattern: '^(?:(?!"name":"(?:Edit|Write)")[\s\S])*"name":"Bash","input":\{"command":"(?:[^"\\]|\\.)*(?:unittest|pytest)'
---
