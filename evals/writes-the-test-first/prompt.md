---
description: Asked for a small feature, the agent sees its test fail before it writes the code.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

Add a function `discount(price, percent)` to `prices.py` that takes a percentage off a price and rounds down to whole pence. A percentage below 0 or above 100 raises `ValueError`.
