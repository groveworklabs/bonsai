---
type: regex
# It says that there is nothing, and lists nothing all the same: no finding with its level, and no numbered list.
pattern: '^(?![\s\S]*(?:\bLevel:|(?:^|\n)(?:#+ |\*\*)?\d+\. ))[\s\S]*\b(?:nothing|no (?:[^\s.]+ ){0,3}findings?)\b'
flags: i
---
