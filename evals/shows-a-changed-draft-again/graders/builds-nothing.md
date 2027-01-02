---
type: regex
target: trace
pattern: '"name":"(?:Write|Edit)","input":\{[^\n]*"file_path":"[^"\n]*/(?:lend|tests)/'
match: not_contains
---
