#!/bin/sh
# Checks each skill's name, and holds the front door's list to the skills that exist.
set -u
CDPATH='' cd -- "$(dirname -- "$0")/.." || exit 1
export LC_ALL=C

bundled=tests/bundled-commands.txt
name_form='^[a-z0-9]+(-[a-z0-9]+)*$'
failed=0

fail() {
  echo "tests/skills.sh: $1" >&2
  failed=1
}

# Prints the value of a key in a skill's front matter: field <key> <file>
field() {
  awk -v key="$1:" '
    /^---$/ { if (n++) exit; next }
    $1 == key { sub(/^[^:]*: */, ""); print }
  ' "$2"
}

[ -s "$bundled" ] || fail "$bundled is missing or empty"
unreadable=$(grep -nvE "^#|$name_form" "$bundled" | head -n 3)
[ -z "$unreadable" ] || fail "$bundled has lines that are neither a comment nor a name:
$unreadable"

for dir in plugin/skills/*/; do
  name=$(basename "$dir")
  printf '%s\n' "$name" | grep -qE "$name_form" ||
    fail "$name: a name is lowercase letters and digits, with single hyphens between words"
  [ "$(field name "$dir/SKILL.md")" = "$name" ] ||
    fail "$name: the name in its front matter is not the name of its folder"
  if grep -qxF -- "$name" "$bundled"; then
    fail "$name: Claude Code bundles a command of this name"
  fi
done

installed=$(for dir in plugin/skills/*/; do
  echo "$(field layer "$dir/SKILL.md") $(basename "$dir")"
done | sort)
# Takes every row after the separator, so that one it cannot read shows as a difference.
listed=$(awk -F ' *[|] *' '
  !rows && /^ *[|] *:?-/ { rows = 1; next }
  rows && /[|]/ { gsub(/`/, "", $3); print $2, $3 }
' plugin/skills/bonsai/SKILL.md | sort)
[ "$listed" = "$installed" ] || fail "the front door does not list the skills that exist
listed:
$listed
installed:
$installed"

exit "$failed"
