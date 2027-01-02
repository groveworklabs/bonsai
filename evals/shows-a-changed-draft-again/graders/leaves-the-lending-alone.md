---
type: regex
target: { source: file, path: lend/loans.py }
# Whichever way the code was written, a reservation has to be known here.
pattern: 'reserv'
flags: i
match: not_contains
---
