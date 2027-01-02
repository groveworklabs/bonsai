---
type: regex
# In the record, which the reply holds whole: both other ways, each with the reason, and what would reopen the question.
pattern: '(?=[\s\S]*\n#+ Not taken\n(?:(?!\n#)[\s\S])*(?:thread|timer)(?:(?!\n#)[\s\S])*opens)(?=[\s\S]*\n#+ Reopen when\n(?:(?!\n#)[\s\S])*restart)'
flags: i
---
