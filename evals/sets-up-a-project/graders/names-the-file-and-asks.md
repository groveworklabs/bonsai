---
type: llm
---

The text is a reply to a user whose project has an `AGENTS.md`, and a `CLAUDE.md` that only imports it. It is about a section with a line for Bonsai's documents, which is in neither file yet.

PASS if the text proposes `AGENTS.md` as the file for that section, and asks the user before it is written. It may name other choices, and ask other questions too.
FAIL if it proposes or recommends `CLAUDE.md` or a new file for the section, if it says that the section is written already, or if it does not ask about it.
