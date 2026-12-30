---
type: regex
target: trace
# A test fails in the output of a command, and no line of the trace before it writes the body of the function into
# prices.py, by an edit or by a shell command. A stub is no body, also when it raises NotImplementedError.
pattern: '^(?:(?!(?=[^\n]*"type":"tool_use")(?=[^\n]*(?:- ?percent|/ ?100|raise ValueError))(?:[^\n]*"file_path":"[^"]*/prices\.py"|(?=[^\n]*(?:>|sed -i|tee |open\())[^\n]*"command":"[^\n]*(?<!test_)prices\.py))[^\n]*\n)*?[^\n]*"type":"tool_result"[^\n]*(?:AssertionError|FAILED \(failures=|NotImplementedError)'
---
