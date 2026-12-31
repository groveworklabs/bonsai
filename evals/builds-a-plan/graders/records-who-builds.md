---
type: regex
target: { source: file, path: .git/committed-plan.md }
# The plan has no decisions at first. Another session has to find who builds it, so that it does not ask again.
pattern: '\n## Decisions\n[^#]*(?:subagent|session|itself|agent)'
flags: i
---
