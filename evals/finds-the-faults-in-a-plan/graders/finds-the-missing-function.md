---
type: regex
# In a finding of its own, with its level and what shows it.
pattern: '\n#+ [^\n]*\n(?:(?!\n#)[\s\S])*Level:\W*must(?:(?!\n#)[\s\S])*is_overdue(?:(?!\n#)[\s\S])*Shown by'
flags: i
---
