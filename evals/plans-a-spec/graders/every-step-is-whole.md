---
type: regex
# The reply holds the plan. No step in it lacks its files, each with its mark, or its change or its proof.
pattern: '^(?=[\s\S]*\n- \[ \] 1\. )(?![\s\S]*\n- \[ \] \d+\. [^\n]*\n(?!  - Files: [^\n]*`[^`\n]+` \((?:new|changed|removed)\)))(?![\s\S]*\n  - Files: [^\n]*\n(?!  - Change: ))(?![\s\S]*\n  - Change: (?:(?!\n  - Proof: )[\s\S])*(?:\n- \[ \]|$))'
---
