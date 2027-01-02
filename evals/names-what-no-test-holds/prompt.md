---
description: Under the directive `coverage`, the review names the one rule that could be lost with every test still passing.
plugins: ["../../plugin"]
model: haiku
max_turns: 60
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill]
---

/bonsai inspect coverage
