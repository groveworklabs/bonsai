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

Load `bonsai:conventions` before you do anything else. The rules on when to ask are there, and so is the form of the line that says where the documents go.

Look at everything first, then report, then ask all your questions in one message. Until the user has answered, install nothing and change no file, also when they asked for just that: they have not seen yet what it does. In a project that is in order, change nothing at all.

## 1. Look

**The engine:**

```sh
"${CLAUDE_PLUGIN_ROOT}/launcher" health
```

**The project:**

```sh
root=$(git rev-parse --show-toplevel) || { echo 'no git repository'; root=$PWD; }
for file in CLAUDE.md .claude/CLAUDE.md CLAUDE.local.md AGENTS.md; do
  [ ! -e "$root/$file" ] || { ls -l "$root/$file"; cat "$root/$file"; }
done
git -C "$root" check-ignore -v docs/bonsai/specs/one.md
```

The last command prints the rule by which git ignores the documents, or nothing. If the instructions name another place for them, run it again with that place.

**How the project is tested,** only if the line for the documents is not there yet: read its CI configuration and its build files, and compare the commands in them with what the instructions and the README say.

## 2. Report

Give one list: what is in order, and what is missing or broken.

- **The engine,** in the words of `health`. Unless they name `/bonsai setup`, an install does not help: the engine is the user's own to repair, or there is none for this machine.
- **The guard,** if the text at session start says that its setting turns it off. That is the user's choice, and `/config` changes it.
- **The instructions.** Claude Code reads an `AGENTS.md` only where none of the other three files is there, or where one of them imports it with `@AGENTS.md`. If it leaves one unread, say so.
- **The line for the documents:** whether it is there, in the form that the conventions give, in a file that Claude Code reads.
- **Documents that git ignores** reach no other clone and no worktree. Say so, and leave the rule as it is.
- **No git repository:** most of Bonsai's skills work with commits and branches. Making one is for the user to decide.

If nothing is missing or broken, say that all is in order and stop here.

## 3. Ask

Ask only about what is missing or broken, each as a question of its own, and do not mention the others:

- **The engine,** only if `health` names `/bonsai setup`. Say what the install does: it downloads one file from Bonsai's releases on GitHub, checks it against the checksum in the plugin, and puts it into `bonsai/` in the user's cache folder, which is `$XDG_CACHE_HOME` or `~/.cache`. Say that the guard is off, or out of date, without it.
- **The section,** word for word as you would write it, and the file it goes into:

  | The project has | The file |
  | :--- | :--- |
  | one file that Claude Code reads | that one |
  | a file that imports `AGENTS.md`, or a link to it | `AGENTS.md` |
  | `CLAUDE.md` and an `AGENTS.md` that it does not import | `CLAUDE.md` |
  | neither | a new `CLAUDE.md` at the root |

  The section is the heading `## Bonsai` and the line for the documents. If the instructions name a place for such documents in their own words, the line names that place. If a section is there already, change only what is wrong in it. `CLAUDE.local.md` belongs to one person, so nothing goes in there.
- **A convention of the project,** as one more line in the section, only where the instructions and the README would lead an agent wrong, such as a test command that works only with a setting that the CI configuration alone shows. Show where you saw it. If one of the instructions is itself wrong, offer to correct it instead. Every session pays for each line, and a wrong one misleads them all, so most projects need none. Then do not speak of it.

## 4. Do what the user agreed to

Install the engine with this command, alone and in plain view:

```sh
"${CLAUDE_PLUGIN_ROOT}/launcher" install
```

Then run `health` again and show what it says. If the install fails, show what it printed, and do not fetch the engine in any other way. Once it runs, the guard works from the next command on, whatever the text at session start said about the engine, unless its setting turns it off.

Write the section as you showed it, and leave the rest of the file as it is.

End with what you changed, what the user said no to and what that leaves off. Make no commit, and say that the changed file is not committed yet.
