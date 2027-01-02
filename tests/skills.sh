#!/bin/sh
# Holds the plugin's skills to their rules, with tests/skills.awk, and the standing rules and the hooks to their budgets.
# Then does the same to made-up skills that each break one rule, because a check that cannot fail proves nothing.
# shellcheck disable=SC2016 # Backquotes in single quotes are the text of a message or of a skill.
set -u
CDPATH='' cd -- "$(dirname -- "$0")/.." || exit 1
root=$(pwd)
export LC_ALL=C

bundled="$root/tests/bundled-commands.txt"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/bonsai test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
failed=0

fail() {
  printf '%s\n' "$1" | sed 's|^|tests/skills.sh: |' >&2
  failed=1
}

# Counts the characters of UTF-8 text: every byte but those that continue a character.
characters() {
  tr -d '\200-\277' | wc -c
}

# The launcher prints its own path, so it is measured from a long one, of more than 400 characters.
long=$(printf '%0200d' 0)
far="$tmp/$long/$long"

# printed <hook> <BONSAI_ENGINE>: the number of characters the hook prints, with no engine in the cache.
printed() {
  BONSAI_ENGINE=$2 XDG_CACHE_HOME="$tmp/nowhere" "$far/launcher" "$1" | characters
}

# The longest line in which the engine says what is in progress. A test of the engine holds it to that.
longest=$(sed -n 's/^const LONGEST_LINE: usize = \([0-9]*\);$/\1/p' engine/src/progress.rs)

# busy <file> <version>: writes an engine of that version which says that much.
busy() {
  mkdir -p "$(dirname "$1")"
  printf '#!/bin/sh\necho "bonsai %s fixture %s"\n' "$2" "$(head -c "$longest" /dev/zero | tr '\0' x)" >"$1"
  chmod +x "$1"
}

# check <plugin>: prints a line for each rule that the plugin in this folder breaks.
check() {
  for dir in "$1"/skills/*/; do
    [ -s "$dir/SKILL.md" ] || echo "$(basename "$dir"): has no SKILL.md"
  done
  # Any other file would be one that nobody checks. A name with a space in it would be two arguments below.
  readable='^\./[^/ ]+/(SKILL|references/[^ ]+)\.md$'
  (cd "$1/skills" && find . ! -type d ! -name .DS_Store) | sort >"$tmp/files"
  grep -vE "$readable" "$tmp/files" |
    sed 's|^\./\(.*\)|skills/\1: a skill holds only SKILL.md, and .md files in references/ with no space in the name|'
  # shellcheck disable=SC2046 # One argument for each file.
  (cd "$1/skills" && awk -f "$root/tests/skills.awk" "$bundled" $(grep -E "$readable" "$tmp/files")) ||
    echo "all skills: awk could not read them"

  rules=$(characters <"$1/standing-rules.md")
  [ "$rules" -lt 4000 ] || echo "standing-rules.md: holds $((rules)) characters and has to stay under 4000: shorten it"
  rm -rf "$far"
  mkdir -p "$far"
  cp "$1/launcher" "$1/standing-rules.md" "$1/engine-pin" "$far/"
  # Every command that a hook runs is measured here, but for one: the engine keeps the guard's answer under the same limit,
  # and its own test holds that.
  measured='session-start|subagent-start'
  run=$(tr -d ' \n' <"$1/hooks/hooks.json" | grep -o '"command":"[^"]*"\(,"args":\[[^]]*]\)*')
  [ -n "$run" ] || echo "hooks.json: no command can be read from it"
  printf '%s\n' "$run" |
    grep -vxE "(\"command\":\"\\$\{CLAUDE_PLUGIN_ROOT}/launcher\",\"args\":\[\"($measured|guard)\"])?" |
    sed 's|^|hooks.json: tests/skills.sh has to measure this command, or exempt it with the reason: |'
  # Half of the 10,000 characters that Claude Code passes on whole. Which line follows the rules depends on where the
  # launcher looked for the engine: in the cache, where BONSAI_ENGINE says, or beside itself. What is in progress follows
  # when an engine runs, also when its guard is turned off and when it is an earlier one.
  version=$(head -n 1 "$1/engine-pin")
  for hook in $(echo "$measured" | tr '|' ' '); do
    {
      printed "$hook" ''
      printed "$hook" /nowhere
      : >"$far/bonsai"
      printed "$hook" ''
    } >"$tmp/sizes"
    {
      busy "$far/bonsai" "$version"
      CLAUDE_PLUGIN_OPTION_GUARD=false
      export CLAUDE_PLUGIN_OPTION_GUARD
      printed "$hook" ''
      unset CLAUDE_PLUGIN_OPTION_GUARD
      rm "$far/bonsai"
      busy "$tmp/nowhere/bonsai/0.0.1/bonsai" 0.0.1
      sum=$(shasum -a 256 <"$tmp/nowhere/bonsai/0.0.1/bonsai")
      for asset in macos-aarch64 linux-x86_64 linux-aarch64; do
        echo "0.0.1 bonsai-$asset ${sum%% *}" >>"$far/engine-pin"
      done
      printed "$hook" ''
      rm -r "$tmp/nowhere"
      cp "$1/engine-pin" "$far/"
    } >"$tmp/busy"
    least=$rules
    [ "$hook" != session-start ] || least=$((rules + longest))
    [ "$(sort -n "$tmp/busy" | head -n 1)" -gt "$least" ] ||
      echo "launcher $hook: prints less than the standing rules and what is in progress"
    size=$(sort -n "$tmp/sizes" "$tmp/busy" | tail -n 1)
    [ "$size" -lt 5000 ] ||
      echo "launcher $hook: prints up to $((size)) characters and has to stay under 5000: shorten its lines or the standing rules"
  done
}

[ -n "$longest" ] || fail "cannot read from engine/src/progress.rs how long a line may be"
[ -s "$bundled" ] || fail "$bundled is missing or empty"
unreadable=$(grep -nvE '^#|^[a-z0-9]+(-[a-z0-9]+)*$' "$bundled" | head -n 3)
[ -z "$unreadable" ] || fail "$bundled has lines that are neither a comment nor a name:
$unreadable"

faults=$(check plugin)
[ -z "$faults" ] || fail "$faults"

# From here on, made-up skills. A `bad` or an `edited` row names a fault, and then a skill that has that one and no other.

# A line break, as the replacement in a `sed` script takes it.
newline='\
'

# filler <characters>
filler() {
  head -c "$1" /dev/zero | tr '\0' x
}

# plugin <name>: starts a plugin with our launcher, rules, conventions and front door, and no other skill.
plugin() {
  made="$tmp/$1"
  mkdir -p "$made/skills"
  cp plugin/launcher plugin/standing-rules.md plugin/engine-pin "$made/"
  cp -R plugin/hooks "$made/"
  cp -R plugin/skills/bonsai plugin/skills/conventions "$made/skills/"
  # Nor do the skills exist here that write what the front door reads.
  awk '/^\| [a-z]/ && !/^\| (front-door|conventions) / { next } /^  reads: / { $0 = "  reads: none" } 1' \
    plugin/skills/bonsai/SKILL.md >"$made/skills/bonsai/SKILL.md"
  description='Does one thing.'
  : >"$tmp/expected"
}

# skill <name> <layer> <stage> <calls> <reads> <writes> [<text>]: adds a skill, and its row in the front door's table.
skill() {
  mkdir "$made/skills/$1"
  cat >"$made/skills/$1/SKILL.md" <<END
---
name: $1
description: $description
metadata:
  layer: $2
  stage: $3
  calls: $4
  reads: $5
  writes: $6
---

Load bonsai:conventions. ${7:-}
END
  echo "| $2 | \`$1\` | Does one thing. |" >>"$made/skills/bonsai/SKILL.md"
}

# reference <skill> <text>: gives a skill a reference file.
reference() {
  mkdir "$made/skills/$1/references"
  echo "$2" >"$made/skills/$1/references/more.md"
}

# change <file> <sed script>
change() {
  sed "$2" "$made/$1" >"$tmp/changed" && cp "$tmp/changed" "$made/$1"
}

# pad <skill> <bytes>: fills its SKILL.md up to that size.
pad() {
  file="$made/skills/$1/SKILL.md"
  size=$(wc -c <"$file")
  { filler $(($2 - size - 1)); echo; } >>"$file"
}

# expect <start of a line>: the check has to print one line that starts like this.
expect() {
  printf '%s\n' "$1" >>"$tmp/expected"
}

# bad <fault> <the arguments of skill>...
bad() {
  expect "$2: $1"
  shift
  skill "$@"
}

# edited <fault> <name> <sed script>: a technique skill whose SKILL.md the script changes.
edited() {
  bad "$1" "$2" technique none none none none
  change "skills/$2/SKILL.md" "$3"
}

# verdict: the check has to print the expected lines and no other.
verdict() {
  check "$made" >"$tmp/printed" 2>"$tmp/errors"
  wrong=$(awk '
    FILENAME == ARGV[1] { expected[++n] = $0; next }
    {
      for (i = 1; i <= n; i++) if (!found[i] && index($0, expected[i]) == 1) { found[i] = 1; next }
      print "not expected: " $0
    }
    END { for (i = 1; i <= n; i++) if (!found[i]) print "not found: " expected[i] }
  ' "$tmp/expected" "$tmp/printed")
  [ -z "$wrong" ] || fail "made-up skills, ${made##*/}:
$wrong
$(cat "$tmp/errors")"
}

plugin 'a good set'
skill raise loop implement 'draw saw' plan plan 'Load bonsai:draw, then bonsai:saw. Say that /bonsai sand comes next.'
skill draw stage plan 'saw sand' none 'plan report' 'Load bonsai:saw.'
reference draw 'Load bonsai:sand.'
skill saw technique none none report none
pad saw 7999
# As long as they may be, in characters of two bytes.
description=$(filler 199 | sed 's/x/é/g')
skill sand technique debug none none none
filler 3999 | sed 's/x/é/g' >"$made/standing-rules.md"
verdict

plugin 'a set whose headers cannot be read'
edited 'has no front matter' headless '1d'
edited 'line 4 does not belong' tools "s/^metadata:/allowed-tools: Bash$newline&/"
edited 'line 4 does not belong' folded "s/^metadata:/  and more$newline&/"
edited 'line 4 does not belong' named-twice "s/^metadata:/name: named-twice$newline&/"
edited 'line 4 does not belong' described-twice "s/^metadata:/description: And this.$newline&/"
edited 'line 3 does not belong' described-as-nothing 's/^\(description: \).*/\1/'
edited 'its front matter needs' undescribed '/^description:/d'
edited 'its front matter needs' unfinished '/^  writes:/d'
edited 'line 7 has to be `  calls: `' keyless '/^  calls:/d'
edited 'line 7 has to be `  calls: `' key-twice 's/^  calls:/  stage:/'
edited 'line 7 has to be `  calls: `' wrapped "s/^  calls: /  calls:$newline    /"
edited 'line 6 has to be `  stage: `' top-level 's/^  stage/stage/'
edited 'line 6 has to be `  stage: `' tabbed "s/^  stage/$(printf '\t')stage/"
edited 'line 8 has to be `  reads: `' listed 's/^  reads: none/  reads: [report]/'
edited 'line 8 has to be `  reads: `' numbered 's/^  reads: none/  reads: 7/'
edited 'line 8 has to be `  reads: `' trailing 's/^  reads: none/& /'
bad 'line 7: `none` stands alone' none-and-more loop none 'none saw' none none 'Load bonsai:saw.'
bad 'line 9 names `report` twice' written-twice technique none none none 'report report'
# YAML ends the first three early, and reads no text at all in the others.
n=0
for description in 'Answers a review, such as #12.' 'Takes one step: the next.' 'Takes these steps:' \
  '>' '"Quoted."' '# later' '[one]' null Yes; do
  n=$((n + 1))
  bad 'line 3: YAML reads this description' "yaml-$n" technique none none none none
done
description='Does what bonsai:saw does.'
bad 'line 3: a description loads no skill' loading technique none none none none
description='Does one thing.'
# No fault: one of the skills above may be the one that writes it.
skill patient technique none none handoff none
verdict

plugin 'a set with one fault in each skill'
skill saw technique none none none none
skill draw stage plan none none report

edited 'the name in its front matter' renamed 's/^name: .*/name: another/'
bad 'a name is lowercase' Capital technique none none none none
bad 'a name is lowercase' 404 technique none none none none
bad 'YAML or a header gives' off technique none none none none
bad 'YAML or a header gives' any technique none none none none
bad 'YAML or a header gives' none technique none none none none
bad 'Claude Code bundles' review technique none none none none
expect 'empty: has no SKILL.md'
mkdir "$made/skills/empty"
bad 'the front door has to list it' unlisted technique none none none none
change skills/bonsai/SKILL.md '/`unlisted`/d'
bad 'the front door has to list it' listed-twice technique none none none none
echo '| technique | `listed-twice` | Does one thing. |' >>"$made/skills/bonsai/SKILL.md"
expect 'bonsai: its table lists `stage gone`'
echo '| stage | `gone` | Is not there. |' >>"$made/skills/bonsai/SKILL.md"

# The first two have the same layer, and what calls one of them has no fault.
bad '`branch` is not one of the layers' no-layer branch none saw none none 'Load bonsai:saw.'
bad '`branch` is not one of the layers' no-layer-either branch none none none none
skill of-no-layer loop none no-layer none none 'Load bonsai:no-layer.'
bad '`front-door` is not one of the layers' second-door front-door none none none none
bad '`sleep` is not one of the stages' no-stage technique sleep none none none
bad '`debug verify` is not one of the stages' two-stages technique 'debug verify' none none none
bad 'a stage skill owns a stage' ownerless stage none none none none
bad 'the stage `plan` belongs to `draw`' second-owner loop plan none none none
bad 'a skill of the layer `project` owns no stage' project-owner project verify none none none
expect 'bonsai: a skill of the layer `front-door` owns no stage'
change skills/bonsai/SKILL.md 's/^  stage: none/  stage: commit/'
expect 'conventions: a skill of the layer `conventions` owns no stage'
change skills/conventions/SKILL.md 's/^  stage: none/  stage: learn/'

bad 'calls `draw`, which is not on a level below' upward technique none draw none none 'Load bonsai:draw.'
bad 'calls `draw`, which is not on a level below' sideways style none draw none none 'Load bonsai:draw.'
bad 'calls `bonsai`, which is not on a level below' to-the-door loop none bonsai none none 'Load bonsai:bonsai.'
expect 'conventions: calls `saw`, which is not on a level below'
change skills/conventions/SKILL.md 's/^  calls: none/  calls: saw/'
echo 'Load bonsai:saw.' >>"$made/skills/conventions/SKILL.md"
bad 'calls `nobody`, but there is no such skill' to-nobody loop none nobody none none 'Load bonsai:nobody.'
bad 'declares that it calls `saw`' silent loop none saw none none 'Say that /bonsai saw comes next.'
bad 'its text says `bonsai:saw`' undeclared loop none none none none 'Load bonsai:saw.'
bad 'its text says `bonsai:saw`' undeclared-aside loop none none none none
reference undeclared-aside 'Load bonsai:saw.'
bad 'its text says `bonsai:nobody`, but there is no such' misspelt loop none none none none 'Load bonsai:nobody.'
bad '`conventions` is not listed in `calls`' over-declared loop none conventions none none
edited 'its SKILL.md has to say that it loads' unruly 's/bonsai:conventions/the conventions/'
reference unruly 'Load bonsai:conventions.'
bad '`calls: any` is for the front door' anything loop none any none none

bad '`reads: diary` is not one of the kinds' reads-diary technique none none diary none
bad '`writes: diary` is not one of the kinds' writes-diary technique none none none diary
bad 'reads `handoff`, which no skill writes' waiting technique none none handoff none

bad 'links to `references/gone.md`' astray technique none none none none 'Read [this](references/gone.md#a-part).'

skill holder technique none none none none
reference holder 'Nothing to load.'
for file in holder/notes.md holder/references/more.txt holder/references/other.MD 'holder/references/a name.md' loose.md; do
  expect "skills/$file: a skill holds only"
  echo 'Load bonsai:nobody.' >"$made/skills/$file"
done

# Quotes that the JSON for a subagent has to escape.
filler 3000 | tr x '"' >"$made/standing-rules.md"
expect 'launcher subagent-start: prints up to'
expect 'hooks.json: tests/skills.sh has to measure this command, or exempt it with the reason: "command":"${CLAUDE_PLUGIN_ROOT}/launcher","args":["stop"]'
change hooks/hooks.json 's/"guard"/"stop"/'
verdict

plugin 'a set in which everything is as large as it may be'
# Ten skills that a loop can load, each counted once: the conventions, itself, `middle` and seven of the largest.
description=$(filler 190)
seven='load-1 load-2 load-3 load-4 load-5 load-6 load-7'
for n in 1 2 3 4 5 6 7; do
  skill "load-$n" technique none none none none
  pad "load-$n" 7999
done
skill middle stage audit "$seven" none none "$(echo "$seven" | sed 's/load/bonsai:load/g')"
pad middle 1000
skill longest-chain loop none 'middle load-1' none none 'Load bonsai:middle and bonsai:load-1.'
pad longest-chain $(((25000 - 10 * 250) * 3 - $(wc -c <"$made/skills/conventions/SKILL.md") - 7 * 7999 - 1000))
skill heavy technique none none none none
pad heavy 7999
description=$(filler 199)
skill wordy technique none none none none
description=$(filler 190)
left=$((6999 - $(sed -n 's/^description: //p' "$made"/skills/*/SKILL.md | tr -d '\n' | wc -c)))
while [ "$left" -gt 190 ]; do
  skill "more-$left" technique none none none none
  left=$((left - 190))
done
description=$(filler "$left")
skill last technique none none none none
filler 3999 >"$made/standing-rules.md"
verdict

# One character more of each.
expect "longest-chain: the skills it can load come to more than"
expect "heavy: SKILL.md holds 8000 bytes"
for name in longest-chain heavy; do change "skills/$name/SKILL.md" '/^Load/s/$/x/'; done
expect 'wordy: its description holds 200 characters'
expect 'all skills: their descriptions hold 7000 characters'
change skills/wordy/SKILL.md 's/^description: /&x/'
expect 'standing-rules.md: holds 4000 characters'
printf x >>"$made/standing-rules.md"
verdict

plugin 'a set whose lists cannot be read'
expect 'conventions: cannot read the layers'
expect 'conventions: cannot read the table of stages'
expect 'conventions: cannot read the table of document kinds'
change skills/conventions/references/header.md 's/^[0-9]\. /- /; s/^## Stages/## All stages/'
change skills/conventions/SKILL.md 's/^| Kinds /| Kind /'
expect 'bonsai: the front door has to declare `calls: any`'
change skills/bonsai/SKILL.md 's/calls: any/calls: none/'
expect 'conventions: its layer has to be'
change skills/conventions/SKILL.md 's/layer: conventions/layer: project/'
change skills/bonsai/SKILL.md 's/^| conventions |/| project |/'
expect 'launcher session-start: prints less'
expect 'launcher subagent-start: prints less'
echo 'exit 0' >"$made/launcher"
expect 'hooks.json: no command can be read'
echo '{}' >"$made/hooks/hooks.json"
verdict

plugin 'a set with a file that is not there'
ln -s nowhere "$made/skills/conventions/references/gone.md"
expect 'all skills: awk could not read'
verdict

# One character over the limit for one hook and one place of the engine, and just under it for every other.
for most in 'session-start cache' 'session-start variable' 'session-start beside' 'subagent-start cache'; do
  plugin "a set with a launcher that prints most at $most"
  cat >"$made/launcher" <<END
#!/bin/sh
if [ -n "\$BONSAI_ENGINE" ]; then place=variable; elif [ -f "\${0%/*}/bonsai" ]; then place=beside; else place=cache; fi
size=4999
[ "\$1 \$place" != "$most" ] || size=5000
head -c \$size /dev/zero | tr '\\0' x
END
  expect "launcher ${most% *}: prints up to 5000"
  verdict
done

exit "$failed"
