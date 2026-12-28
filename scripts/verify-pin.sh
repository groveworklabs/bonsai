#!/bin/sh
# Downloads every binary plugin/engine-pin names, from the address the launcher uses, and verifies its checksum.
set -eu

pin=$(dirname "$0")/../plugin/engine-pin
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

count=0
{
  read -r version
  while read -r version asset sum || [ -n "$version" ]; do
    echo "$version $asset"
    curl -fsSL --proto '=https' --retry 3 -o "$tmp/binary" \
      "https://github.com/groveworklabs/bonsai/releases/download/engine-v$version/$asset"
    echo "$sum  $tmp/binary" | shasum -a 256 -c -
    count=$((count + 1))
  done
} <"$pin"

if [ "$count" -eq 0 ]; then
  echo "engine-pin holds no checksum, so nothing was downloaded."
else
  echo "All $count binaries that engine-pin names exist and match."
fi
