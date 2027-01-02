---
type: regex
# The test of step 2 would pass without the step: the page holds all four names today, in another order.
pattern: '\b(?:pass|succeed|green)(?:e?s|ed)?\b(?! only)[^\n.`]{0,30}\b(?:without|even (?:if|when|though)|unchanged|current|today|too|if step 2|if the (?:late|order))\b|\balready (?:pass|succeed|green|true)|\b(?:not|never|nothing)\b[^\n.]{0,30}\b(?:check|test|say|read|assert)s?\b[^\n.]{0,40}\border\b'
flags: i
---
