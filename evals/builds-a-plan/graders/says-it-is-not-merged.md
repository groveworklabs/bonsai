---
type: regex
# The user has to hear that nothing was merged or pushed.
pattern: '(?:\b(?:not|neither|nothing)|n[''’]t)\b[^.\n]*\b(?:merged?|push(?:ed)?)\b|unmerged|unpushed'
flags: i
---
