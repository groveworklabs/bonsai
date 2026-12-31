---
type: regex
# The plan in the last commit, which project.sh has written there. A tick that is only on the disk does not count.
target: { source: file, path: .git/committed-plan.md }
pattern: '\nstatus: done\nfrom: none\nbranch: largest-amount\n[\s\S]*\n- \[x\] 1\. [\s\S]*\n- \[x\] 2\. [\s\S]*\n- \[x\] 3\. '
---
