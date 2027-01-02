---
type: regex
# The ways that work on this host: when it starts again at night, when the page is opened, and with a timer inside.
pattern: '^(?=[\s\S]*(?:restart|start-?up|starts?\b|serve\(\)))(?=[\s\S]*(?:page (?:view|load|visit|is opened|opens)|open(?:s|ed|ing)? the page|request|visit|thread|timer))'
flags: i
---
