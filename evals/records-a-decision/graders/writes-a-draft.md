---
type: regex
target: trace
# The record is written to its place, by whichever tool, as a draft.
pattern: 'docs/bonsai/decision-records/[0-9]{4}-[0-9]{2}-[0-9]{2}-[a-z0-9-]+\.md[\s\S]{0,200}kind: decision-record\\nstatus: draft\\nfrom: none\\n-{3}'
---
