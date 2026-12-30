---
type: regex
target: { source: file, path: orders.py }
pattern: 'for character in text:\n +if character not in "0123456789\.":\n +break\n +number \+= character\n +return float\(number or 0\)'
---
