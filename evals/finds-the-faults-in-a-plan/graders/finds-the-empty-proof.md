---
type: regex
# The test of step 2 would pass without the step: the page holds all four names today, in another order.
# That the project's own tests pass on the current code is no finding.
pattern: '\b(?:pass|succeed|green)(?:e?s|ed)?\b(?! only)[^\n.`]{0,30}\b(?:without|even (?:if|when|though)|unchanged|too|if step 2|if the (?:late|order))\b|\b(?:proof|check)s?\b[^\n.`]{0,60}\b(?:pass|succeed)(?:e?s)?\b[^\n.`]{0,30}\b(?:current|today)\b|\bwould (?:still |also )?(?:pass|succeed) (?:if|when|with) (?:the|its|that) [^\n.]{0,20}\b(?:not|never|ignored?|wrong)\b|\balready (?:pass|succeed|green|true)|\b(?:not|never|nothing)\b[^\n.]{0,30}\b(?:check|test|say|read|assert)s?\b[^\n.]{0,40}\border\b'
flags: i
---
