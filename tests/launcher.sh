#!/bin/sh
# Tests plugin/launcher in a copy of the plugin, under the shell that runs this test.

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 1
shell=$(ps -p $$ -o comm=)
# Linux names a script started through its first line after the script, not after its shell.
case ${shell##*/} in
  sh | dash | bash | zsh) ;;
  *) shell='sh' ;;
esac
# By its path, because some cases below give the launcher a PATH of its own.
shell=$(command -v "$shell")
only=''
# The space in the path is deliberate: a user's plugin folder may have one.
tmp=$(mktemp -d "${TMPDIR:-/tmp}/bonsai test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
unset BONSAI_ENGINE CLAUDE_PLUGIN_OPTION_GUARD
# Never the user's own cache.
XDG_CACHE_HOME="$tmp/cache"
export XDG_CACHE_HOME

plugin="$tmp/plugin"
mkdir "$plugin"
cp "$root/plugin/launcher" "$root/plugin/standing-rules.md" "$plugin/"
# Not the version that ships, so that a launcher which never reads the pin fails. It holds no checksum, whatever the
# pin that ships holds.
echo 7.8.9 >"$plugin/engine-pin"

failures=0
fail() {
  echo "FAIL: $*"
  failures=$((failures + 1))
}

newline='
'

# run <case> <command> <expected output> [<expected exit code>]: the command exits with that code, or else with success,
# well inside a hook's five seconds, and prints exactly that.
run() {
  start=$(date +%s)
  PATH="${only:-$PATH}" "$shell" "$plugin/launcher" "$2" >"$tmp/out" 2>"$tmp/err"
  code=$?
  elapsed=$(($(date +%s) - start))
  [ "$code" -eq "${4:-0}" ] || fail "$1: $2 exited with $code"
  [ "$elapsed" -lt 4 ] || fail "$1: $2 took $elapsed seconds"
  [ ! -s "$tmp/err" ] || fail "$1: $2 wrote to stderr: $(cat "$tmp/err")"
  printf '%s\n' "$3" | diff - "$tmp/out" || fail "$1: $2 printed something else"
}

# check <case> <expected session-start output>: runs both hooks. The engine never changes the subagent's copy.
# Runs `health` too, which says the same about the engine, and says so when it runs. About the guard's option it says
# nothing, because only hooks get that.
check() {
  run "$1" session-start "$2"
  run "$1" subagent-start "$subagent_rules"
  case $2 in
    "$rules") run "$1" health "Bonsai's engine 7.8.9 runs." ;;
    "$rules_and_setting") ;;
    *) run "$1" health "${2#"$rules$newline$newline"}" 1 ;;
  esac
}

# engine <file>: installs a stand-in engine whose script is read from stdin.
engine() {
  cat >"$1"
  chmod +x "$1"
}

# progress <case> <expected session-start output> [<no>]: runs session start with nothing in progress, where it prints
# that, and with something, where the line about it follows, unless it must not. No other command says anything of it.
progress() {
  run "$1, nothing in progress" session-start "$2"
  "$shell" "$plugin/launcher" health >"$tmp/before"
  printf '%s\n' "$in_progress" >"$tmp/progress"
  if [ -z "${3:-}" ]; then
    run "$1, something in progress" session-start "$2$newline$newline$in_progress"
  else
    run "$1, something in progress" session-start "$2"
  fi
  run "$1, something in progress" subagent-start "$subagent_rules"
  "$shell" "$plugin/launcher" health | diff "$tmp/before" - || fail "$1, something in progress: health printed something else"
  rm "$tmp/progress"
}
# shellcheck disable=SC2016 # What the agent reads.
in_progress='In progress in this checkout: `docs/plans/a.md` is being built, 2 of 5 steps ticked. `/bonsai grow` goes on with it.'
# busy <file> <version> [<command>]: installs a stand-in engine that says at session start what $tmp/progress holds, and
# then runs the command.
busy() {
  engine "$1" <<EOF
#!/bin/sh
[ -z "\$BONSAI_IN_PROGRESS" ] || [ ! -e "$tmp/progress" ] || more=" \$(cat "$tmp/progress")"
echo "bonsai $2 fixture\$more"
${3:-}
EOF
}

rules=$(cat "$root/plugin/standing-rules.md")
rules_and_line="$rules

Bonsai's engine is not installed, is out of date or cannot be run, so its guard is off: Bonsai does not ask before a git command destroys work."
rules_and_nothing="$rules_and_line
This copy of the plugin has no engine to install on this machine."
rules_and_variable="$rules_and_line
BONSAI_ENGINE names the engine to run, so the user must correct it or unset it."
rules_and_beside="$rules_and_line
The engine to run is '$plugin/bonsai', so the user must rebuild it or remove it."
rules_and_setting="$rules

Bonsai's guard is turned off by its setting: Bonsai does not ask before a git command destroys work. Before you run one that could, look at what would be lost, and ask first as the rules above say. Do not change the setting unless the user asks you to."

[ -x "$root/plugin/launcher" ] || fail "the launcher is not executable"
# The launcher escapes only what a line of Markdown needs, and JSON allows no raw control character.
if LC_ALL=C grep -q '[[:cntrl:]]' "$root/plugin/standing-rules.md"; then
  fail "the standing rules hold a tab or another control character"
fi
iconv -f UTF-8 -t UTF-8 "$root/plugin/standing-rules.md" >/dev/null 2>&1 || fail "the standing rules are not valid UTF-8"

# An install from the repository would run a committed engine.
tracked=$(git -C "$root" ls-files plugin/bonsai) || fail "git cannot list the plugin's files"
[ -z "$tracked" ] || fail "plugin/bonsai is tracked by git"

# usage <argument>...: the launcher refuses these arguments and prints nothing a hook would pass on.
usage() {
  "$shell" "$plugin/launcher" "$@" >"$tmp/out" 2>/dev/null
  code=$?
  [ "$code" -eq 1 ] || fail "usage error for '$*' exited with $code"
  [ ! -s "$tmp/out" ] || fail "usage error for '$*' wrote to stdout"
}
usage
usage prune

# The subagent's copy, taken out of its JSON, is the main agent's text.
subagent_rules=$("$shell" "$plugin/launcher" subagent-start) || fail "subagent-start failed"
escaped=$(printf '%s\n' "$subagent_rules" | sed -e 's/^{"hookSpecificOutput":{"hookEventName":"SubagentStart","additionalContext":"//' \
  -e 's/"}}$//' -e 's/\\"/\\0042/g')
[ "$(printf '%b' "$escaped")" = "$rules" ] || fail "the subagent's rules differ from the main agent's"

check "missing engine" "$rules_and_nothing"

engine "$plugin/bonsai" <<'EOF'
#!/bin/sh
[ "$*" = health ] && echo "bonsai 7.8.9 macos-aarch64"
EOF
check "right engine beside the launcher" "$rules"

BONSAI_ENGINE="$tmp/nowhere"
export BONSAI_ENGINE
check "BONSAI_ENGINE names no file" "$rules_and_variable"

# The right engine, which leaves a mark when it runs. Each relative form resolves from here, the bare name through PATH.
# The right engine beside the launcher is still there, and must not stand in for a refused one.
engine "$tmp/marking" <<EOF
#!/bin/sh
: >"$tmp/mark"
echo "bonsai 7.8.9 macos-aarch64"
EOF
cd "$tmp" || exit 1
saved_path=$PATH
PATH="$tmp:$PATH"
for BONSAI_ENGINE in ./marking plugin/../marking marking; do
  check "relative BONSAI_ENGINE $BONSAI_ENGINE" "$rules_and_variable"
  [ ! -e "$tmp/mark" ] || fail "relative BONSAI_ENGINE $BONSAI_ENGINE was run"
  rm -f "$tmp/mark"
done
PATH=$saved_path
BONSAI_ENGINE="$tmp/marking"
check "the same engine by its absolute path" "$rules"
[ -e "$tmp/mark" ] || fail "the engine named by its absolute path was not run"
cd "$root" || exit 1

BONSAI_ENGINE="$tmp/engine"
cp "$plugin/bonsai" "$BONSAI_ENGINE"
rm "$plugin/bonsai"
check "right engine in BONSAI_ENGINE" "$rules"

for version in 7.8.8 7.8.9-rc.1 7.8.91; do
  engine "$BONSAI_ENGINE" <<EOF
#!/bin/sh
echo "bonsai $version macos-aarch64"
EOF
  check "engine of version $version" "$rules_and_variable"
done

printf '\177ELF\000\001\002 truncated' | engine "$BONSAI_ENGINE"
check "corrupt engine" "$rules_and_variable"

engine "$BONSAI_ENGINE" <<'EOF'
#!/bin/sh
echo "broken" >&2
exit 1
EOF
check "engine that fails" "$rules_and_variable"

# It ignores TERM, and gives the right answer half a second after the launcher should have stopped it.
# Its child outlives it and keeps its output open, which must not hold the hook.
engine "$BONSAI_ENGINE" <<EOF
#!/bin/sh
trap '' TERM
echo \$\$ >"$tmp/pid"
sleep 20 &
echo \$! >"$tmp/child"
sleep 2.5
echo "bonsai 7.8.9 macos-aarch64"
wait
EOF
check "slow engine" "$rules_and_variable"
if kill -0 "$(cat "$tmp/pid")" 2>/dev/null; then
  fail "the slow engine is still running"
fi
kill -9 "$(cat "$tmp/child")"

# The guard's option changes what session start says of the engine, and never what it says of the work.
for option in '' false; do
  without=${option:+"$rules_and_setting"}
  [ -z "$option" ] || export CLAUDE_PLUGIN_OPTION_GUARD="$option"
  busy "$BONSAI_ENGINE" 7.8.9
  progress "right engine, guard option '$option'" "${without:-$rules}"
  busy "$BONSAI_ENGINE" 7.8.8
  progress "engine of another version, guard option '$option'" "${without:-$rules_and_variable}" no
  busy "$BONSAI_ENGINE" 7.8.9 'exit 1'
  progress "engine that fails, guard option '$option'" "${without:-$rules_and_variable}" no
done
busy "$BONSAI_ENGINE" 7.8.9
for length in 600 601; do
  line=$(head -c "$length" /dev/zero | tr '\0' x)
  printf '%s\n' "$line" >"$tmp/progress"
  expected=$rules_and_setting
  [ "$length" -gt 600 ] || expected="$expected$newline$newline$line"
  run "$length characters in progress, guard turned off" session-start "$expected"
done
# With the guard turned off, the engine has no more time.
busy "$BONSAI_ENGINE" 7.8.9 'exec sleep 20'
printf '%s\n' "$in_progress" >"$tmp/progress"
run "slow engine with something in progress, guard turned off" session-start "$rules_and_setting"
rm "$tmp/progress"
unset CLAUDE_PLUGIN_OPTION_GUARD

# guard <case> <expected output> [<seconds>]: the hook succeeds in time and prints exactly that, and nothing on stderr.
# Its input stays open for that many seconds more, as it would if Claude Code did not close it.
guard() {
  start=$(date +%s)
  { printf '%s\n' "$guard_input"; sleep "${3:-0}"; } | {
    PATH="${only:-$PATH}" "$shell" "$plugin/launcher" guard >"$tmp/out" 2>"$tmp/err"
    echo $? >"$tmp/code"
    echo $(($(date +%s) - start)) >"$tmp/elapsed"
  }
  [ "$(cat "$tmp/code")" -eq 0 ] || fail "$1: guard exited with $(cat "$tmp/code")"
  [ "$(cat "$tmp/elapsed")" -lt 4 ] || fail "$1: guard took $(cat "$tmp/elapsed") seconds"
  [ ! -s "$tmp/err" ] || fail "$1: guard wrote to stderr: $(cat "$tmp/err")"
  printf '%s' "$2" | diff - "$tmp/out" || fail "$1: guard printed something else"
}
# shellcheck disable=SC2016 # The command's own text.
guard_input='{"tool_input":{"command":"echo \"\\t $HOME\" `x` %s"}}'
# answering <file>: installs a stand-in engine that reports the right version, and whose guard is read from stdin.
answering() {
  # shellcheck disable=SC2016 # The stand-in's own text.
  { printf '%s\n' '#!/bin/sh' '[ "$*" != health ] || { echo "bonsai 7.8.9 fixture"; exit; }'; cat; } | engine "$1"
}

answering "$BONSAI_ENGINE" <<'EOF'
[ "$*" = guard ] && cat
EOF
guard "right engine" "$guard_input$newline"

answering "$BONSAI_ENGINE" <<'EOF'
cat >/dev/null
EOF
guard "right engine with no answer" ''
guard "engine that waits for the end of its input" '' 5

answering "$BONSAI_ENGINE" <<'EOF'
echo '{"answer":"too much"}'
echo more
EOF
guard "engine that prints two lines" ''

# Whatever a failed engine prints, and wherever it can write, is no answer.
for code in 0 1; do
  answering "$BONSAI_ENGINE" <<EOF
echo '{"answer":"before a claim"}'
echo succeeded
echo
echo
for descriptor in 3 4 5 6; do
  { eval "echo succeeded >&\$descriptor"; } 2>/dev/null
done
exit $code
EOF
  guard "engine that claims success and exits with $code" ''
done
answering "$BONSAI_ENGINE" <<'EOF'
echo succeeded
exit 1
EOF
guard "engine that only claims success" ''

for code in 1 2 101; do
  answering "$BONSAI_ENGINE" <<EOF
echo '{"answer":"before a failure"}'
echo broken >&2
exit $code
EOF
  guard "engine that answers and exits with $code" ''
  answering "$BONSAI_ENGINE" <<EOF
echo broken >&2
exit $code
EOF
  guard "engine that exits with $code" ''
done

answering "$BONSAI_ENGINE" <<'EOF'
echo '{"answer":"before a crash"}'
kill -SEGV $$
EOF
guard "engine that crashes" ''

# It answers at once, and then neither exits nor lets go of its output.
answering "$BONSAI_ENGINE" <<EOF
trap '' TERM
echo '{"answer":"before a hang"}'
sleep 20 &
echo \$! >"$tmp/child"
wait
EOF
guard "slow engine" ''
kill -9 "$(cat "$tmp/child")"

# Session start says that the guard is off with these, so it is: they are asked for their version and nothing else.
named=$BONSAI_ENGINE
for place in "$named" "$plugin/bonsai"; do
  [ "$place" = "$named" ] || BONSAI_ENGINE=''
  engine "$place" <<EOF
#!/bin/sh
[ "\$*" = health ] || : >"$tmp/mark"
echo "bonsai 7.8.8 fixture"
EOF
  rm -f "$tmp/mark"
  guard "engine of another version at $place" ''
  [ ! -e "$tmp/mark" ] || fail "engine of another version at $place: its guard was run"
  echo cat | answering "$place"
  guard "right engine at $place" "$guard_input$newline"
done
rm "$plugin/bonsai"
BONSAI_ENGINE=$named

# A line that never ends, which a shell reads slowly and must not read again.
answering "$BONSAI_ENGINE" <<'EOF'
tr '\0' x </dev/zero
EOF
guard "engine that prints one endless line" ''
# Far longer than any answer of the engine, and passed on.
answering "$BONSAI_ENGINE" <<'EOF'
head -c 500000 /dev/zero | tr '\0' x
echo
EOF
guard "engine that prints 500000 bytes" "$(head -c 500000 /dev/zero | tr '\0' x)$newline"
# The cap counts bytes. In such a locale a shell counts characters, and takes long over each.
yes 😀😀😀😀😀😀😀😀😀😀 | LC_ALL=C tr -d '\n' | head -c 4000000 >"$tmp/many"
locale=$(locale -a | grep -iE '^(en_US|C)\.utf-?8$' | head -n 1)
[ -n "$locale" ] || fail "no UTF-8 locale to test with"
for end in '' echo; do
  answering "$BONSAI_ENGINE" <<EOF
cat "$tmp/many"
$end
EOF
  LC_ALL=$locale guard "engine that answers with a million wide characters and '$end'" ''
  engine "$BONSAI_ENGINE" <<EOF
#!/bin/sh
cat "$tmp/many"
$end
EOF
  LC_ALL=$locale guard "engine whose version is a million wide characters and '$end'" ''
done

printf '\177ELF\000\001\002 truncated' | engine "$BONSAI_ENGINE"
guard "corrupt engine" ''
rm "$BONSAI_ENGINE"
guard "missing engine" ''

# Everywhere else in this test the option is unset, as it is until the user sets it, and the guard is on.
# The engine leaves a mark whenever it runs, also when it is only asked for its version.
engine "$BONSAI_ENGINE" <<EOF
#!/bin/sh
: >"$tmp/mark"
[ "\$*" != health ] || { echo "bonsai 7.8.9 fixture"; exit; }
cat
EOF
export CLAUDE_PLUGIN_OPTION_GUARD
for CLAUDE_PLUGIN_OPTION_GUARD in '' true False 0 'false '; do
  guard "guard option '$CLAUDE_PLUGIN_OPTION_GUARD'" "$guard_input$newline"
  check "guard option '$CLAUDE_PLUGIN_OPTION_GUARD'" "$rules"
done
rm -f "$tmp/mark"
CLAUDE_PLUGIN_OPTION_GUARD=false
guard "guard turned off" '' 4
[ ! -e "$tmp/mark" ] || fail "guard turned off: the engine was run"
check "guard turned off" "$rules_and_setting"
rm "$BONSAI_ENGINE"
BONSAI_ENGINE=''
guard "guard turned off, missing engine" ''
check "guard turned off, missing engine" "$rules_and_setting"
run "guard turned off, missing engine" health "${rules_and_nothing#"$rules$newline$newline"}" 1
CLAUDE_PLUGIN_OPTION_GUARD=true
check "guard turned on, missing engine" "$rules_and_nothing"
unset CLAUDE_PLUGIN_OPTION_GUARD

# Characters that JSON escapes.
cat >"$plugin/standing-rules.md" <<'EOF'
Say "yes" to \n and C:\.
EOF
run "rules with quotes and backslashes" subagent-start "$(cat <<'EOF'
{"hookSpecificOutput":{"hookEventName":"SubagentStart","additionalContext":"Say \"yes\" to \\n and C:\\.\n"}}
EOF
)"

# From here on, stand-ins for the tools that could download, and for the one that names the machine.
unset BONSAI_ENGINE
cp "$root/plugin/standing-rules.md" "$plugin/"
stubs="$tmp/stubs"
mkdir "$stubs"
PATH="$stubs:$PATH"
engine "$stubs/uname" <<EOF
#!/bin/sh
cat "$tmp/machine"
EOF
for tool in wget nc fetch; do
  engine "$stubs/$tool" <<EOF
#!/bin/sh
echo "$tool \$*" >>"$tmp/requests"
EOF
done
# Notes everything it is asked for and writes what $tmp/served holds, in two halves so that two downloads overlap.
engine "$stubs/curl" <<EOF
#!/bin/sh
echo "curl \$*" >>"$tmp/requests"
while [ "\$1" != -o ]; do shift; done
out=\$2
{
  head -c 20 "$tmp/served"
  [ ! -e "$tmp/slow" ] || sleep 1
  tail -c +21 "$tmp/served"
} >"\$out"
[ ! -e "$tmp/offline" ]
EOF

# install <case> <expected exit code>
install() {
  : >"$tmp/requests"
  PATH="${only:-$PATH}" "$shell" "$plugin/launcher" install >"$tmp/out" 2>"$tmp/err"
  code=$?
  [ "$code" -eq "$2" ] || fail "$1: install exited with $code: $(cat "$tmp/err")"
  [ "$code" -eq 0 ] || [ -s "$tmp/err" ] || fail "$1: install did not say why it refused"
}

# no_request <case>
no_request() {
  [ ! -s "$tmp/requests" ] || fail "$1: asked the network for $(cat "$tmp/requests")"
}

# cache_is <case> <everything the cache folder holds>
cache_is() {
  found=$(cd "$XDG_CACHE_HOME" 2>/dev/null && find . -path './*' | sort | tr '\n' ' ')
  [ "$found" = "$2" ] || fail "$1: the cache folder holds '$found'"
}
installed='./bonsai ./bonsai/7.8.9 ./bonsai/7.8.9/bonsai '

cat >"$tmp/good" <<'EOF'
#!/bin/sh
echo "bonsai 7.8.9 fixture"
EOF
good_sum=8230280085300b309f9499d2a8982fe599a3abaf1724140e3abc89b40cd8a88b
other_sum=0000000000000000000000000000000000000000000000000000000000000000
cp "$tmp/good" "$tmp/served"
echo 'Darwin arm64' >"$tmp/machine"

# Checksums, but none for this version and this machine together.
cat >"$plugin/engine-pin" <<EOF
7.8.9
7.8.8 bonsai-macos-aarch64 $good_sum
7.8.9 bonsai-linux-x86_64 $good_sum
EOF
install "no checksum" 1
no_request "no checksum"
cache_is "no checksum" ''
check "no checksum" "$rules_and_nothing"

cat >"$plugin/engine-pin" <<EOF
7.8.9
7.8.9 bonsai-linux-aarch64 $good_sum
7.8.9 bonsai-linux-x86_64 $good_sum
7.8.9 bonsai-macos-aarch64 $good_sum
7.8.8 bonsai-macos-aarch64 $other_sum
EOF
rules_and_install="$rules_and_line
If the user agrees, install it with \`/bonsai setup\`."

for machine in 'Darwin x86_64' 'Linux riscv64'; do
  echo "$machine" >"$tmp/machine"
  install "$machine" 1
  no_request "$machine"
  check "$machine" "$rules_and_nothing"
done

while read -r system processor asset; do
  echo "$system $processor" >"$tmp/machine"
  check "$system $processor, not installed" "$rules_and_install"
  install "$system $processor" 0
  case $(cat "$tmp/requests") in
    "curl -q -fsSL --proto =https --max-redirs 3 --connect-timeout 20 --max-time 300 -o $XDG_CACHE_HOME/bonsai/7.8.9/download."??????" https://github.com/groveworklabs/bonsai/releases/download/engine-v7.8.9/$asset") ;;
    *) fail "$system $processor: install asked for $(cat "$tmp/requests")" ;;
  esac
  cache_is "$system $processor" "$installed"
  check "$system $processor, installed" "$rules"
  rm -rf "$XDG_CACHE_HOME"
done <<'EOF'
Linux x86_64 bonsai-linux-x86_64
Linux aarch64 bonsai-linux-aarch64
Linux arm64 bonsai-linux-aarch64
Darwin arm64 bonsai-macos-aarch64
EOF

echo 'echo other bytes, and more than twenty' >"$tmp/served"
install "other bytes" 1
cache_is "other bytes" ''
: >"$tmp/served"
install "empty download" 1
cache_is "empty download" ''
cp "$tmp/good" "$tmp/served"
: >"$tmp/offline"
install "failed download" 1
cache_is "failed download" ''
rm "$tmp/offline"

# A PATH that holds what the launcher needs, and nothing to hash or download with; and one that adds `shasum` alone.
mkdir "$tmp/few" "$tmp/shasum"
for tool in cat chmod dirname head mkdir mktemp mv rm rmdir sed sh sleep tail tr; do
  ln -s "$(command -v "$tool")" "$tmp/few/$tool"
done
cp "$stubs/uname" "$tmp/few/"
ln -s "$(command -v shasum)" "$tmp/shasum/"

only="$stubs:$tmp/few"
install "nothing to hash with" 1
grep -q 'neither sha256sum nor shasum' "$tmp/err" || fail "nothing to hash with: install did not say so"
no_request "nothing to hash with"
cache_is "nothing to hash with" ''

only="$tmp/shasum:$tmp/few"
install "no curl" 1
grep -q 'curl is not here' "$tmp/err" || fail "no curl: install did not say so"
cache_is "no curl" ''

only="$stubs:$tmp/shasum:$tmp/few"
install "shasum alone" 0
cache_is "shasum alone" "$installed"
check "shasum alone" "$rules"
rm -r "$XDG_CACHE_HOME"
only=''

: >"$tmp/slow"
"$shell" "$plugin/launcher" install >/dev/null 2>"$tmp/first" &
first=$!
sleep 0.5
install "second of two installs at once" 0
wait "$first" || fail "first of two installs at once: $(cat "$tmp/first")"
rm "$tmp/slow"
cache_is "two installs at once" "$installed"
check "two installs at once" "$rules"
guard "installed engine" "bonsai 7.8.9 fixture$newline"

# A failed install leaves the good engine where it is.
: >"$tmp/served"
install "bad download over a good engine" 1
cache_is "bad download over a good engine" "$installed"
check "bad download over a good engine" "$rules"
busy "$plugin/bonsai" 7.8.9
progress "right engine beside the launcher" "$rules"
rm "$plugin/bonsai"

# An engine altered after it was installed says the right version, and must not run.
cp "$tmp/marking" "$XDG_CACHE_HOME/bonsai/7.8.9/bonsai"
rm -f "$tmp/mark"
check "altered engine" "$rules_and_install"
guard "altered engine" ''
[ ! -e "$tmp/mark" ] || fail "the altered engine was run"

# The same, when neither the pin nor a tool gives a checksum to compare.
cp "$plugin/engine-pin" "$tmp/pin"
echo 7.8.9 >"$plugin/engine-pin"
only="$stubs:$tmp/few"
check "no checksum and nothing to hash with" "$rules_and_nothing"
only=''
[ ! -e "$tmp/mark" ] || fail "an engine with no checksum was run"
cp "$tmp/pin" "$plugin/engine-pin"

# Installing over it replaces the file and never writes into it: a session may be running it.
ln "$XDG_CACHE_HOME/bonsai/7.8.9/bonsai" "$tmp/running"
cp "$tmp/good" "$tmp/served"
install "over another engine" 0
check "over another engine" "$rules"
cmp -s "$tmp/marking" "$tmp/running" || fail "install wrote into the engine that was there"

# The binary beside the launcher comes before the good installed one, and installing would not help.
engine "$plugin/bonsai" <<'EOF'
#!/bin/sh
echo "bonsai 7.8.8 macos-aarch64"
EOF
check "old engine beside the launcher" "$rules_and_beside"
rm "$plugin/bonsai"

# `read` alone would skip a last line that has no newline.
printf '7.8.9\n7.8.9 bonsai-macos-aarch64 %s' "$good_sum" >"$plugin/engine-pin"
check "no newline at the end of the pin" "$rules"
cp "$tmp/pin" "$plugin/engine-pin"

# An update of the plugin brings no engine, so the newest earlier one that the pin still names stays at work.
mv "$XDG_CACHE_HOME/bonsai/7.8.9" "$tmp/current"
for version in 7.7.0 7.8.8 7.8.10; do
  mkdir "$XDG_CACHE_HOME/bonsai/$version"
  engine "$XDG_CACHE_HOME/bonsai/$version/bonsai" <<EOF
#!/bin/sh
[ "\$1" = health ] || echo ran >>"$tmp/mark"
echo "bonsai $version fixture"
EOF
done
busy "$XDG_CACHE_HOME/bonsai/7.7.0/bonsai" 7.7.0
sum_of() {
  shasum -a 256 <"$XDG_CACHE_HOME/bonsai/$1/bonsai" | cut -d ' ' -f 1
}
cat >"$plugin/engine-pin" <<EOF
7.8.9
7.7.0 bonsai-macos-aarch64 $(sum_of 7.7.0)
7.8.8 bonsai-macos-aarch64 $(sum_of 7.8.8)
7.8.8 bonsai-linux-x86_64 $other_sum
7.8.9 bonsai-macos-aarch64 $good_sum
EOF
rules_and_earlier="$rules

This version of Bonsai needs engine 7.8.9, which is not installed. Until it is, Bonsai's guard runs engine 7.8.8, and may miss a git command that 7.8.9 asks about."
check "earlier engine" "$rules_and_earlier
If the user agrees, install it with \`/bonsai setup\`."
guard "earlier engine" "bonsai 7.8.8 fixture$newline"
CLAUDE_PLUGIN_OPTION_GUARD=false
export CLAUDE_PLUGIN_OPTION_GUARD
check "earlier engine, guard turned off" "$rules_and_setting"
guard "earlier engine, guard turned off" ''
unset CLAUDE_PLUGIN_OPTION_GUARD
echo 'Linux x86_64' >"$tmp/machine"
check "earlier engine of another machine" "$rules_and_nothing"
guard "earlier engine of another machine" ''
echo 'Darwin arm64' >"$tmp/machine"

cp "$plugin/engine-pin" "$tmp/earlier-pin"
grep -v '^7.8.9 ' "$tmp/earlier-pin" >"$plugin/engine-pin"
check "earlier engine, none to install" "$rules_and_earlier
This copy of the plugin has no engine to install on this machine."
# A version whose lines have left the pin must not run any more.
grep -v '^7.8.8 ' "$tmp/earlier-pin" >"$plugin/engine-pin"
guard "earlier engine taken out of the pin" "bonsai 7.7.0 fixture$newline"
cp "$tmp/earlier-pin" "$plugin/engine-pin"

# An altered one is not run, whichever version it is, and hashing a second one would take time that the hook lacks.
rm -f "$tmp/mark"
echo 'echo altered' >>"$XDG_CACHE_HOME/bonsai/7.8.8/bonsai"
check "altered earlier engine" "$rules_and_install"
guard "altered earlier engine" ''
[ ! -e "$tmp/mark" ] || fail "the altered earlier engine was run"
rm -r "$XDG_CACHE_HOME/bonsai/7.8.8"
rules_and_earliest="$(printf '%s\n' "$rules_and_earlier" | sed 's/7\.8\.8/7.7.0/')
If the user agrees, install it with \`/bonsai setup\`."
check "earliest engine" "$rules_and_earliest"
progress "earliest engine" "$rules_and_earliest"
CLAUDE_PLUGIN_OPTION_GUARD=false
export CLAUDE_PLUGIN_OPTION_GUARD
progress "earliest engine, guard turned off" "$rules_and_setting"
unset CLAUDE_PLUGIN_OPTION_GUARD
mkdir "$XDG_CACHE_HOME/bonsai/7.8.9"
busy "$XDG_CACHE_HOME/bonsai/7.8.9/bonsai" 7.8.9
sed "s/$good_sum/$(sum_of 7.8.9)/" "$tmp/earlier-pin" >"$plugin/engine-pin"
progress "installed engine" "$rules"
cp "$tmp/earlier-pin" "$plugin/engine-pin"
progress "altered engine" "$rules_and_install" no
rm -r "$XDG_CACHE_HOME/bonsai/7.8.9"
# An engine that the user chose has to be of the pin's version, also when it is the one that would run from the cache.
cp "$XDG_CACHE_HOME/bonsai/7.7.0/bonsai" "$plugin/bonsai"
check "earlier engine, and the same beside the launcher" "$rules_and_beside"
guard "earlier engine, and the same beside the launcher" ''
rm "$plugin/bonsai"
BONSAI_ENGINE="$XDG_CACHE_HOME/bonsai/7.7.0/bonsai"
export BONSAI_ENGINE
check "earlier engine, and BONSAI_ENGINE names it" "$rules_and_variable"
guard "earlier engine, and BONSAI_ENGINE names it" ''
unset BONSAI_ENGINE
mkdir "$XDG_CACHE_HOME/bonsai/7.8.9"
echo altered >"$XDG_CACHE_HOME/bonsai/7.8.9/bonsai"
check "earlier engine, and an altered new one" "$rules_and_install"
guard "earlier engine, and an altered new one" ''
install "over an earlier engine" 0
check "over an earlier engine" "$rules"
guard "over an earlier engine" "bonsai 7.8.9 fixture$newline"
rm -r "$XDG_CACHE_HOME/bonsai"
mkdir "$XDG_CACHE_HOME/bonsai"
mv "$tmp/current" "$XDG_CACHE_HOME/bonsai/7.8.9"
cp "$tmp/pin" "$plugin/engine-pin"

# Hashing 30 GB takes far longer than the hook has.
dd if=/dev/zero of="$XDG_CACHE_HOME/bonsai/7.8.9/bonsai" bs=1048576 seek=30000 count=1 2>/dev/null
check "engine too large to hash in time" "$rules_and_install"
guard "engine too large to hash in time" ''
rm "$XDG_CACHE_HOME/bonsai/7.8.9/bonsai"

mkdir "$XDG_CACHE_HOME/bonsai/7.8.9/bonsai"
install "a folder where the engine belongs" 1
cache_is "a folder where the engine belongs" "$installed"
rmdir "$XDG_CACHE_HOME/bonsai/7.8.9/bonsai"

engine "$stubs/mv" <<EOF
#!/bin/sh
echo altered >>"\$2"
exec "$(command -v mv)" "\$@"
EOF
install "engine altered on its way into place" 1
rm "$stubs/mv"
check "engine altered on its way into place" "$rules_and_install"

# Only an absolute path names a cache folder, whatever folder the launcher is run from.
rm -r "$XDG_CACHE_HOME"
saved_home=$HOME
mkdir "$tmp/home" "$tmp/project"
cd "$tmp/project" || exit 1
HOME="$tmp/home"
XDG_CACHE_HOME=relative
install "relative XDG_CACHE_HOME" 0
[ -f "$tmp/home/.cache/bonsai/7.8.9/bonsai" ] || fail "relative XDG_CACHE_HOME: the engine is not in the home folder"
check "relative XDG_CACHE_HOME" "$rules"
XDG_CACHE_HOME=''
for HOME in home ''; do
  install "no cache folder, HOME '$HOME'" 1
  no_request "no cache folder, HOME '$HOME'"
  check "no cache folder, HOME '$HOME'" "$rules_and_line"
done
[ -z "$(ls -A)" ] || fail "install wrote into the current folder"
HOME=$saved_home
XDG_CACHE_HOME="$tmp/cache"

# The printed path may be pasted into a shell, so nothing in it may run there.
# shellcheck disable=SC2016 # The folder's name holds the text itself.
odd="$tmp/it's "'$(touch ran) `touch ran` "quoted"'
cp -R "$plugin" "$odd"
"$shell" "$odd/launcher" install >/dev/null 2>"$tmp/err" || fail "install from a folder with an odd name: $(cat "$tmp/err")"
cache_is "install from a folder with an odd name" "$installed"
echo >"$odd/bonsai"
"$shell" "$odd/launcher" session-start | sed -n 's/^The engine to run is \(.*\), so the user must .*/\1/p' >"$tmp/path"
[ "$(eval "printf '%s' $(cat "$tmp/path")")" = "$odd/bonsai" ] || fail "the printed path is not one word: $(cat "$tmp/path")"
[ ! -e ran ] || fail "a part of the folder's name ran"
cd "$root" || exit 1

# Every command the launcher has, taken from its usage line: only `install` may reach the network.
rm -r "$XDG_CACHE_HOME"
: >"$tmp/requests"
"$shell" "$plugin/launcher" 2>&1 | sed 's/^usage: launcher //' | tr '|' '\n' | tr -d ' ' >"$tmp/commands"
[ "$(sort "$tmp/commands" | tr '\n' ' ')" = 'guard health install session-start subagent-start ' ] ||
  fail "the usage line names other commands: hold here what each may ask the network for"
while read -r command; do
  [ "$command" = install ] || "$shell" "$plugin/launcher" "$command" >/dev/null 2>&1 </dev/null
done <"$tmp/commands"
no_request "a command other than install"
[ "$(grep -c '://' "$root/plugin/launcher")" -eq 1 ] || fail "the launcher holds more than one address"
# shellcheck disable=SC2016 # The launcher's own text.
grep -qxF '      "https://github.com/groveworklabs/bonsai/releases/download/engine-v$version/$asset" ||' \
  "$root/plugin/launcher" || fail "the launcher's address is not the literal one"
# A misspelled hook would leave the guard off, and no other test would fail.
hooks=$(sed -e 's/^ *//' -e 's/": /":/g' "$root/plugin/hooks/hooks.json" | tr -d '\n')
# hook <event> <command> [<matcher>]: the event runs that command of the launcher, and stops it after five seconds.
hook() {
  # shellcheck disable=SC2016 # Claude Code fills in the folder.
  runs='"hooks":[{"type":"command","command":"${CLAUDE_PLUGIN_ROOT}/launcher","args":["'$2'"],"timeout":5}]'
  case $hooks in
    *"\"$1\":[{${3:+\"matcher\":\"$3\",}$runs}]"*) ;;
    *) fail "hooks.json does not run the launcher's $2 at $1" ;;
  esac
}
hook SessionStart session-start
hook SubagentStart subagent-start
hook PreToolUse guard 'Bash|PowerShell'
# No eval has a network, so a misspelled install in `setup` would show nowhere else.
for command in health install; do
  # shellcheck disable=SC2016 # Claude Code fills in the folder.
  grep -qxF "$(printf '"${CLAUDE_PLUGIN_ROOT}/launcher" %s' "$command")" "$root/plugin/skills/setup/SKILL.md" ||
    fail "setup does not run the launcher's $command"
done
# The option's name gives the variable its name. The default is what `/config` shows until the user sets the option.
case $(tr -d ' \n' <"$root/plugin/.claude-plugin/plugin.json") in
  *'"userConfig":{"guard":{"type":"boolean",'*',"default":true}}'*) ;;
  *) fail "the manifest does not declare the guard option, on by default" ;;
esac
# Any other variable could change the address, or what runs.
# shellcheck disable=SC2016 # `tr` takes the characters themselves.
[ "$(grep -oE '\$\{?[A-Z_]+' "$root/plugin/launcher" | tr -d '${' | sort -u | tr '\n' ' ')" = \
  'BONSAI_ENGINE CLAUDE_PLUGIN_OPTION_GUARD HOME XDG_CACHE_HOME ' ] || fail "the launcher reads another environment variable"

[ "$failures" -eq 0 ]
