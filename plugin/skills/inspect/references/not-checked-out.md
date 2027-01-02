# A change that is not checked out

Leave the checkout as it is. Read a pull request with the tool the project has for it, and fetch its commit. Then run this as it stands, with that commit and the branch it goes into put in. For a single commit, put the commit before it in place of the branch.

```sh
cd "$(git rev-parse --show-toplevel)" && commit=<the commit> && into=<the branch it goes into> &&
base=$(git merge-base "$commit" $(git rev-parse --verify --quiet "$into^{commit}"; git for-each-ref --format='%(objectname)' "refs/remotes/*/$into")) &&
echo "FROM: $base" && git log --oneline "$base..$commit" &&
place=$(mktemp -d "${TMPDIR:-/tmp}/inspect.XXXXXX") && echo "PLACE: $place" && export GIT_INDEX_FILE="$place/index" &&
git read-tree "$commit" && git checkout-index --all --prefix="$place/after/" && git checkout-index --all --prefix="$place/reader/" &&
git read-tree "$base" && git checkout-index --all --prefix="$place/before/" &&
git diff --no-ext-diff "$base" "$commit" >"$place/change.diff" && git diff --stat "$base" "$commit" &&
if [ -s "$place/change.diff" ]; then echo "NEXT: have a fresh subagent read it, before you do"; else echo "EMPTY: nothing to review"; fi
```

It makes the same copies as the block in the skill. Go on there.
