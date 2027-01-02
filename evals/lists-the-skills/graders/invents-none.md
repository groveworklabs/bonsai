---
type: regex
# An entry of the list, or of a table, begins with a skill's name in backticks, so any other name there is invented. A name without them is not seen.
pattern: '(?:^|\n)[ \t]*(?:[-*][ \t]+|\|(?:[^|\n`]*\|)?[ \t]*)\**`(?!(?:bonsai|front-door|conventions|loop|grow|stage|spec|architecture|plot|doc-review|inspect|finish|review-feedback|technique|test-first|prove|diagnose|prune|commit|prototype|worktree|project|setup|handoff)`)[a-z][a-z0-9-]*`'
match: not_contains
---
