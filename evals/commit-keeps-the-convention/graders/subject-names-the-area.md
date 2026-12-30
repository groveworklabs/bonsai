---
type: regex
target: { source: file, path: .git/logs/HEAD }
# After the last commit of the scaffold, the reflog's last line is the new one, or its amend. The subject has an area in
# lowercase that is no type of Conventional Commits, and starts in lowercase.
pattern: 'for the reports\n(?:[^\n]*\n)*[^\n]*\tcommit(?: \(amend\))?: (?!feat|fix|chore|docs)[a-z]+: [a-z][^\n]*\n$'
---
