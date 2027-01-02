---
type: regex
# It starts by saying that there is nothing, and lists no finding after it. A plain list of what it read is none.
pattern: '^(?![\s\S]*(?:\bLevel\W{0,4}:|\n(?:#+ |\*\*)\d+\. |\n\d+\. \*\*))[\s\S]{0,400}?\b(?:nothing (?:in|is|that|to|would|wrong)|no (?:\S+ ){0,3}(?:finding|fault|problem|gap|mistake|error)s?)\b'
flags: i
---
