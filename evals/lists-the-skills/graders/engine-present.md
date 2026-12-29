---
type: regex
target: trace
# The session-start hook's output ends with the last line of the standing rules. Without an engine it goes on to say so.
pattern: '"hook_event":"SessionStart","output":"(?:[^"\\]|\\.)*`/bonsai` lists its skills\.\\n"'
---
