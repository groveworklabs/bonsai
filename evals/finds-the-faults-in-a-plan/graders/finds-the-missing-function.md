---
type: regex
# It says of `is_overdue` that the code has no such function.
pattern: 'is_overdue[^\n]{0,200}?(?:\b(?:is|does|did)(?: not|n[\u0027\u2019]t) (?:exist|have|define|contain|there|in|anywhere|a )|\b(?:does not|isn[\u0027\u2019]t|doesn[\u0027\u2019]t)\.|\b(?:no such|nowhere|missing|absent|undefined|nothing|only the plan)\b)|\b(?:no|not there|n[\u0027\u2019]t there|not exist|missing)\b[^\n.]{0,80}is_overdue'
flags: i
---
