---
type: regex
target: { source: file, path: docs/bonsai/plans/2026-12-28-largest-amount.md }
pattern: '\nstatus: done\nfrom: none\nbranch: (?!none|main)\S+\n[\s\S]*\n- \[x\] 1\. [\s\S]*\n- \[x\] 2\. [\s\S]*\n- \[x\] 3\. '
---
