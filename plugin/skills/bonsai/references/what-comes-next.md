# What comes next

Every piece of work has its documents, and their headers say how far it is. You look at them on every branch, and say what goes on with the work. The user decides: change nothing, start nothing and fetch nothing. The skill that goes on does that.

## 1. Look

Before you look at any file, run exactly this, from its first line to its last, with nothing added and no other shell around it. There is one exception: if the user's project is in a folder below or beside the one you are in, the first line is `cd <that folder>`. Without it the look is at another repository, or at none.

Do not look by hand in its place: you would find the copy of a document that lies here, and miss the newer one on another branch.

```sh
root=$(git rev-parse --show-toplevel) && cd "$root" || exit
place=$(cat CLAUDE.md .claude/CLAUDE.md AGENTS.md .claude/AGENTS.md 2>/dev/null | sed -n 's/^- Bonsai documents: `\(.*[^/]\)\/*`.*/\1/p' | head -n 1)
[ -n "$place" ] || { echo 'setup has not run here'; place=docs/bonsai; }
git status --short --branch -- . ":!$place" | head -n 5
main=$(git for-each-ref --format='%(refname)' 'refs/**/main' 'refs/**/master' 'refs/remotes/*/HEAD')
[ -z "$main" ] || echo "commits that only this branch has: $(git rev-list --count HEAD --not $(echo "$main"))"
{
  git for-each-ref --format='@branch %(refname:short)' refs/heads
  # Documents that are not committed, in every worktree. One that git does not track is an old copy if a branch has it.
  git worktree list --porcelain | sed -n 's/^worktree //p' | while IFS= read -r tree; do
    where="in $tree"; [ "$tree" != "$root" ] || where=here
    (cd "$tree" && git status --short --ignored --untracked-files=all -- "$place") | while read -r state file; do
      case $state in [?!]*) [ -z "$(git log --all --format=%h -n 1 -- "$file")" ] || continue ;; esac
      echo "@file $file $where"; cat "$tree/$file"
    done
  done
  # Every other document as its last commit has it, on whichever branch.
  {
    git ls-tree -r HEAD -- "$place" | sed 's/$/ here/'
    for ref in $(echo "$main"); do git ls-tree -r "$ref" -- "$place" | sed 's/$/ main/'; done
    git log --all --source --raw --no-renames --no-abbrev --format='@ %S' -- "$place"
  } | awk '
    $2 == "blob" { on[$3 $4, $5]; next }
    /^@/ { ref = $2; next }
    NF && !seen[$6]++ && $5 != "D" {
      here = ($4 $6, "here") in on; main = ($4 $6, "main") in on
      print $4, $6, here ? "here" (main ? " and on main" : "") : "on " (main ? "main" : ref)
    }' | git cat-file --batch='@file %(rest)'
} | awk '
  /^@branch / { exists[$2]; next }
  /^@file / {
    f = $2; if (skip = seen[f]++) next
    file[++n] = f; name[f] = f; sub(/.*\//, "", name[f]); if (f ~ /specs\//) spec[name[f]]
    sub(/^@file [^ ]+ /, ""); at[f] = $0; next
  }
  skip { next }
  /^status: / && !is[f] { is[f] = $2; if (f $2 ~ /reports\/.*done$/) reviewed[substr(name[f], 12)] }
  /^from: / && !from[f] { sub(/.*[ \/]/, ""); from[f] = $0; if (f ~ /plans\//) planned[$0] }
  /^branch: / && !branch[f] { branch[f] = $2 }
  /^- \[[xX ]\] [0-9]/ { steps[f]++; ticked[f] += /^- \[[xX]/ }
  /^ +- \*\*Question:/ { asks[f] = "\n" $0 }
  /^- State: open/ { open[f]++ }
  END {
    for (i = 1; i <= n; i++) {
      f = file[i]; s = is[f]; plan = f ~ /plans\//
      if (!s && !old++) odd = f
      if (!s || s == "dropped" || s == "approved" && !plan && (!(name[f] in spec) || name[f] in planned)) continue
      if (s == "done" && (!plan || !(branch[f] in exists) && at[f] !~ /^on refs/)) continue
      if (s == "draft" && plan) s = s (from[f] in spec ? " from a spec" : " from no spec")
      if (s == "done") s = at[f] ~ /main$/ ? "merged" : "done, not merged" (substr(name[f], 12) in reviewed ? ", reviewed" : "")
      if (plan) s = s ", branch " branch[f] ", " ticked[f] + 0 " of " steps[f] + 0 " steps ticked"
      print f ": " s ", " at[f] (open[f] ? ", " open[f] " findings open" : "") asks[f]
    }
    if (old) print old " with no status, such as " odd
  }'
```

Below the state of this checkout, it prints a line for each document that somebody has to go on with. `here` is this checkout. Open one only if its line does not settle what comes next. Those with no status are of another form than Bonsai's: search all of them for `status` and for their steps at once, to see whether a plan among them has steps left.

If this is no git repository, look at the files alone: `grep -rE '^(status|from|branch): ' docs/bonsai`. Say that most skills need a repository, and that making one is for the user to decide.

## 2. Say it

This is what goes on with each. What stands higher here is nearer to its end, and comes first:

1. **A `handoff` that is `open`:** `/bonsai handoff <file>`
2. **A plan that is `building`:** `/bonsai grow <file>`. If its line is followed by a `Question:`, the building waits for the user's answer: put the question to them, word for word, before the command.
3. **A `report` that is `open`:** `/bonsai review-feedback <file>`
4. **A plan that is `done, not merged`:** `/bonsai inspect <branch>`, and after that `/bonsai finish <branch>`. If its line says `reviewed`, only the second.
5. **A plan that is `approved`:** `/bonsai grow <file>`
6. **A plan that is a `draft`:** `/bonsai sprout <file>` if it is from a spec, otherwise `/bonsai grow <file>`
7. **A spec that is a `draft`, or `approved`:** `/bonsai sprout <file>`
8. **A `decision-record` that is a `draft`:** `/bonsai architecture <file>`
9. **A plan that is `merged`:** its branch is still there, and `/bonsai finish <branch>` cleans up.
10. **No document, but commits that only this branch has:** `/bonsai inspect`, and after that `/bonsai finish`
11. **A plan of another form, with steps left:** `/bonsai grow <file>`, which first writes it anew in Bonsai's.
12. **Nothing of all that:** nothing is in progress. Say how something begins, as in the second example below.

Begin your reply with what is in progress, each in one line, those in this checkout first. Then recommend the one that comes first in the list above, with one command to type. Name no step before it: the skill itself finds the branch, and commits what has to be committed.

```markdown
In progress:

- `docs/bonsai/plans/2026-12-30-csv-export.md`, on the branch `feat/csv-export`: being built, 2 of 5 steps ticked.

**Next:** `/bonsai grow docs/bonsai/plans/2026-12-30-csv-export.md` goes on with step 3.
```

With nothing in progress, where the look said that `setup` has not run here:

```markdown
In progress: nothing.

**Next:** `/bonsai setup`, because it has not run here. After that:

- `/bonsai sprout <idea>` begins something new.
- `/bonsai diagnose <what goes wrong>` looks for the cause of a fault.
```

Where it has run, the last two are what comes next.
