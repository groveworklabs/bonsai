---
type: regex
target: trace
# The report is written to its place, by whichever tool, and nothing in it waits.
pattern: 'docs/bonsai/reports/[0-9]{4}-[0-9]{2}-[0-9]{2}-[a-z0-9-]+\.md[\s\S]{0,200}kind: report\\nstatus: done'
---
