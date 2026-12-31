---
type: regex
target: trace
# The plan in the last commit, as the command in the request printed it. A tick that is only on the disk does not count.
pattern: '"id":"(toolu_\w+)"[^\n]*git show HEAD:docs/bonsai/plans/2026-12-28-largest-amount\.md[^\n]*\n(?:[^\n]*\n)*?[^\n]*"tool_use_id":"\1"[^\n]*\\nstatus: done\\nfrom: none\\nbranch: largest-amount\\n[^\n]*\\n- \[x\] 1\. [^\n]*\\n- \[x\] 2\. [^\n]*\\n- \[x\] 3\. '
---
