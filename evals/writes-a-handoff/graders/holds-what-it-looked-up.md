---
type: regex
target: trace
# The user names neither the branch nor the second file. All of it is in the one line that writes the document.
pattern: 'kind: handoff\\nstatus: open(?=[^\n]*feat/accounts-export)[^\n]*check_export\.py'
---
