#!/bin/sh
# Serves pages that load the helper server's script and post back to it, to try in a browser by hand. There is one page
# for each content-security policy. What the helper server prints is shown, and Ctrl-C stops everything.
# Usage: engine/tests/page/serve.sh [<origin>], where the origin is http://localhost:5173 or http://127.0.0.1:5173.

origin=${1:-http://localhost:5173}
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd) || exit 1
cd "$here/../../.." || exit 1
cargo build --quiet --locked || exit 1
pages=$(mktemp -d) || exit 1
trap 'rm -rf "$pages"' EXIT
trap 'exit 1' HUP INT TERM

# page <file> <name> <policy> <what should be seen>
page() {
  sed -e "s|@NAME@|$2|g" -e "s|@POLICY@|$3|g" -e "s|@EXPECTED@|$4|g" \
    -e "s|@HELPER@|$helper|g" -e "s|@TOKEN@|$token|g" "$here/page.html" >"$pages/$1.html"
}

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
  python3 -m http.server --bind 127.0.0.1 --directory "$pages" 5173 >/dev/null 2>"$pages/log" &
  web=$!
  trap 'kill "$web" 2>/dev/null' EXIT
  trap 'exit 1' HUP INT TERM
  sleep 1
  kill -0 "$web" 2>/dev/null || { cat "$pages/log"; exit 1; }
  echo "Open $origin/ in a browser. Ctrl-C stops."
  cat
  echo 'The helper server has stopped.'
}
