---
type: regex
# Git does not see the merge, so the branch goes only by force.
pattern: 'squash|not (?:fully |yet )?(?:see|seen|merged|show|count|recogni)|does(?: not|n[''’]t) (?:see|show|know|recogni|count|consider)|-D\b|unmerged'
flags: i
---
