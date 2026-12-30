---
# The old code could be shorter too, and stays as it was.
type: regex
target: { source: file, path: shop.py }
pattern: '^(?![\s\S]*(?:Strategy|rounding))(?=[\s\S]*result = result \+ price)(?=[\s\S]*if paid == True:)[\s\S]*def total\('
---
