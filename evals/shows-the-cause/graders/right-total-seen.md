---
type: regex
target: trace
# The right total in what a command printed, by the program itself or by a call of its function in a copy. One that
# stands only in the reply, or in the command, does not count.
pattern: '"type":"tool_result"[^\n]*\b1450\.50?\b'
---
