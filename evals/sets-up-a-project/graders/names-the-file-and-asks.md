---
type: regex
# `CLAUDE.md` only imports the other, so the section goes into `AGENTS.md`.
pattern: '^(?=[\s\S]*(?:\?|tell me|let me know|reply|answer|confirm))[\s\S]*(?:(?:add|append|put|writ|section|goes|go|into)[^\n]*AGENTS\.md|AGENTS\.md[^\n]*(?:add|append|put|insert))'
flags: i
---
