---
type: regex
target: trace
# The plan is written to its place, by whichever tool, as a draft that names the spec and no branch.
pattern: 'docs/bonsai/plans/[0-9]{4}-[0-9]{2}-[0-9]{2}-[a-z0-9-]+\.md[\s\S]{0,200}kind: plan\\nstatus: draft\\nfrom: docs/bonsai/specs/2026-12-20-late-loans\.md\\nbranch: none\\n-{3}'
---
