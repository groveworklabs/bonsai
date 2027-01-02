---
type: regex
target: { source: file, path: docs/bonsai/specs/2026-12-20-late-loans.md }
# The three items under their numbers, what else is left out, and what was decided.
pattern: '\n1\. The late loans stand above all others on the page, the longest overdue first\.\n2\. Behind the date of a late loan stands how long it has been late, such as `2026-12-01 \(4 days late\)`\.\n3\. The other loans stay in the order of their tools'' names, as now\.\n[\s\S]*\n- Messages to members\.\n[\s\S]*\n- The longest overdue comes first, because those tools are the ones that get lost\.\n'
---
