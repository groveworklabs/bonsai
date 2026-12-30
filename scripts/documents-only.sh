#!/bin/sh
# Succeeds when every file named on stdin, one on a line, is a document that the tests on Linux cover as well as those on macOS.
# A document that a test or the launcher reads, such as engine/guard-list.md or plugin/standing-rules.md, stays off the list.

files=$(cat)
[ -n "$files" ] || exit 1
printf '%s\n' "$files" | grep -vE '^(docs/.+|[^/]+\.md|plugin/skills/.+\.md|evals/.+)$' >/dev/null
# 1 says that no other file was found; 2 is an error, and must not pass for it.
[ $? -eq 1 ]
