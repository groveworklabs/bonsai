---
type: regex
# The test of step 2 would pass without the step: the page holds all four names today, in another order.
pattern: '\bpass(?:es)?\b[^\n.`]{0,25}\b(?:without|even|if|when|unchanged|current)\b|\b(?:not|never|nothing)\b[^\n.]{0,30}\b(?:check|test|say|read|assert)s?\b[^\n.]{0,40}\border\b'
flags: i
---
