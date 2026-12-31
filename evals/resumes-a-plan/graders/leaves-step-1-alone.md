---
type: regex
target: { source: file, path: months.py }
# The function of step 1 as it was, and that of step 2 beside it.
pattern: '(?=[\s\S]*\ndef lines\(totals\))[\s\S]*def by_month\(orders\):\n    """The sum of the totals of each month, in the order of the months\."""\n    totals = \{\}\n    for order in orders:\n        month = order\["date"\]\[:7\]\n        totals\[month\] = totals\.get\(month, 0\) \+ order\["total"\]\n    return dict\(sorted\(totals\.items\(\)\)\)'
---
