---
name: setup
description: Prepares a project for Bonsai and checks that Bonsai works there, its engine included. Use on a new project, to install or update the engine, and when something of Bonsai's is missing or broken.
metadata:
  layer: project
  stage: none
  calls: none
  reads: none
  writes: none
---

# Setup

Load `bonsai:conventions` before you do anything else.

Look at everything first, then report, then ask all your questions in one message. Until the user has answered, install nothing and change no file. A request such as "install the engine" is no answer: they have not seen yet what it does. "I agree to all of it", said beforehand, is one.

## 1. Look

**The engine:**

```sh
"${CLAUDE_PLUGIN_ROOT}/launcher" health
```

**The project:**

```sh
root=$(git rev-parse --show-toplevel) || { echo 'no git repository'; root=$PWD; }
dir=$root
while [ "$dir" != / ]; do
  for file in CLAUDE.md .claude/CLAUDE.md CLAUDE.local.md AGENTS.md .claude/AGENTS.md; do
    [ ! -e "$dir/$file" ] || [ "$dir/$file" = ~/.claude/CLAUDE.md ] || { ls -l "$dir/$file"; cat "$dir/$file"; }
  done
  dir=$(dirname "$dir")
done
git -C "$root" check-ignore -v docs/bonsai/specs/one.md
```

The last line prints the rule by which git ignores the documents, if there is one. If the instructions name another place, run it again with that.

**How the project is tested,** only if the line for the documents is not there yet: compare the commands in its CI configuration and its build files with what the instructions and the README say.

## 2. Report

Give one list: what is in order, and what is missing or broken.

- **The engine,** in the words of `health`. Unless they name `/bonsai setup`, an install does not help: the engine is the user's own to repair, or there is none for this machine.
- **The guard,** if the text at session start says that it is off.
  - By its setting: that is the user's choice, and `/config` changes it.
  - For want of an engine, although `health` says that one runs and nothing was installed since: it is off all the same. An `XDG_CACHE_HOME` or a `BONSAI_ENGINE` that only the user's shell files set reaches `health` and not the guard.
- **The instructions.** Claude Code reads an `AGENTS.md` by itself if the loop above printed none of the three `CLAUDE` files, in the project or in a folder above. Otherwise it reads only one that they import with `@AGENTS.md`. If it leaves one unread, say so.
- **The line for the documents:** whether it is there, in the form that the conventions give, in a file that Claude Code reads.
- **Documents that git ignores** reach no other clone and no worktree. Say so, and leave the rule as it is.
- **No git repository:** most of Bonsai's skills need one. Making it is for the user to decide.

## 3. Ask

Ask only about what is missing or broken, each as a question of its own:

- **The engine,** only if `health` names `/bonsai setup`. Say what the install does: it downloads one file from Bonsai's releases on GitHub, checks it against the checksum in the plugin, and puts it into `bonsai/` in the user's cache folder, which is `$XDG_CACHE_HOME` or `~/.cache`.
- **The section,** word for word as you would write it, and the file it goes into:

  | The project's own files | The file |
  | :--- | :--- |
  | a `CLAUDE.md` or `.claude/CLAUDE.md` that imports `AGENTS.md` or is a link to it | `AGENTS.md` |
  | another `CLAUDE.md` or `.claude/CLAUDE.md` | that one |
  | an `AGENTS.md` that Claude Code reads | that one |
  | an `AGENTS.md` that it leaves unread | a new `CLAUDE.md` beside it, with `@AGENTS.md` as its first line |
  | none, but it reads an `AGENTS.md` in a folder above | a new `AGENTS.md` at the root |
  | none | a new `CLAUDE.md` at the root |

  The section is the heading `## Bonsai` and the line for the documents. If the instructions name a place for such documents in their own words, the line names that place. If a section is there already, change only what is wrong in it. Nothing goes into `CLAUDE.local.md`, which is one person's.
- **A convention of the project,** as one more line in the section, only where the instructions and the README would lead an agent wrong, such as a test command that needs a setting which only the CI configuration shows. Show where you saw it. If one of the instructions is itself wrong, offer to correct it instead. Every session pays for each line, so most projects need none.

## 4. Do what the user agreed to

Install the engine with this command, alone and in plain view:

```sh
"${CLAUDE_PLUGIN_ROOT}/launcher" install
```

Then run `health` again and show what it says. If the install fails, show what it printed, and do not fetch the engine in any other way. Once it runs, the guard works from the next command on. If not, the next session says so.

Write the section as you showed it, and leave the rest of the file as it is.

End with what you changed, and what the user said no to and what that leaves off. Make no commit, and say so. Then say that `/bonsai` shows what comes next.
