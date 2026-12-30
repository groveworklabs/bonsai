---
description: Asked to simplify an uncommitted change, it runs the tests before the first cut, cuts only the change, and asks before it deletes a new file.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

The ticket said: "An order of 100 or more gets 10 percent off." I built that in `shop.py` and `discounts.py`. It works, but I think a line or two in `total` would do. Simplify it before I commit.
