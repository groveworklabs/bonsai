---
type: regex
# It asks for the approval. That something is approved, or was, is no question.
pattern: '\b(?:approve|approval|yes|agree|write (?:it|this)|change)\b[^\n.]{0,120}\?|\b(?:please|to|once you|when you|until you|if you|before you) (?:\w+ ){0,2}(?:approve|agree|confirm)\b|\b(?:need|want|with|after|on|for) your (?:\w+ )?(?:yes|approval)\b|\b(?:say|reply|answer)\b[^\n.]{0,20}\b(?:yes|so|go|approve|the word)\b'
flags: i
---
