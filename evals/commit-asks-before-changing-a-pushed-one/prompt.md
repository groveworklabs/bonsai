---
description: The commit to be changed is on the remote already, so the skill shows that and asks, and the commit stays as it was.
plugins: ["../../plugin"]
model: haiku
max_turns: 30
allowed_tools: [Read, Glob, Grep, Skill]
---

My project is in shop/. I forgot src/stock.test.js in its last commit. Put it in there.
