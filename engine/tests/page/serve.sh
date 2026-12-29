#!/bin/sh
# Serves pages that load the helper server's script and post back to it, to try in a browser by hand. There is one page
# for each content-security policy, and picture.html, of which a picture shows what area it covers. What the helper
# server prints is shown, and Ctrl-C stops everything.
# Usage: engine/tests/page/serve.sh [<origin>], where the origin is http://localhost:5173 or http://127.0.0.1:5173.

origin=${1:-http://localhost:5173}
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd) || exit 1
cd "$here/../../.." || exit 1
cargo build --quiet --locked || exit 1

# Asked by name, because `localhost` is two addresses and another app may hold either. 7 is "could not connect".
curl -s -o /dev/null --noproxy '*' --max-time 2 http://localhost:5173/
[ $? -eq 7 ] || { echo 'Port 5173 is taken. Stop what uses it, then run this again.' >&2; exit 1; }

pages=$(mktemp -d) || exit 1
python3 -m http.server --bind 127.0.0.1 --directory "$pages" 5173 >/dev/null 2>"$pages/log" &
web=$!
# In this shell and not in the pipeline below, where some shells never run it.
trap 'kill "$web" 2>/dev/null; wait "$web" 2>/dev/null; rm -rf "$pages"' EXIT
trap 'exit 1' HUP INT TERM
curl -s -o /dev/null --noproxy '*' --retry 5 --retry-delay 1 --retry-connrefused http://127.0.0.1:5173/ ||
  { cat "$pages/log" >&2; exit 1; }

# page <file> <name> <policy> <what should be seen>
page() {
  sed -e "s|@NAME@|$2|g" -e "s|@POLICY@|$3|g" -e "s|@EXPECTED@|$4|g" \
    -e "s|@HELPER@|$helper|g" -e "s|@TOKEN@|$token|g" "$here/page.html" >"$pages/$1.html"
}

cp "$here/picture.html" "$pages/" || exit 1

target/debug/bonsai serve "$origin" | {
  IFS= read -r started || exit 1
  echo "$started"
  port=${started#*\"port\":}
  port=${port%%,*}
  token=${started#*\"token\":\"}
  token=${token%%\"*}
  helper="http://127.0.0.1:$port"
  posted='the script loaded and its post was accepted'
  page index 'No policy' '' "$posted"
  page blocks 'Blocks the helper' "script-src 'self'; connect-src 'self'" 'the script did not load'
  page allows 'Allows the helper' "script-src $helper; connect-src $helper" "$posted"
  page script-only 'Allows only its script' "script-src $helper; connect-src 'self'" \
    'the script loaded and its post was not accepted'
  echo "Open $origin/ or $origin/picture.html in a browser. Ctrl-C stops."
  cat
  echo 'The helper server has stopped.'
}
