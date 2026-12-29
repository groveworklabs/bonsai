# Platform findings

[ADR-0001](adr/0001-markdown-skills-rust-engine-plugin.md) rests on ten behaviours of Claude Code, the browsers and the operating system. This document says which of them hold, how each was run and what was not tried. The pull request named with each holds the full evidence.

- **Held:** it worked wherever it was run.
- **Held with a condition:** it works only when something is set up, and the entry says what.
- **Waiting:** it has not been run.

A verdict does not cover what stands under "Not tried".

| # | Behaviour | Verdict | Condition, or what to know first | Not tried | Evidence |
| :-- | :--- | :--- | :--- | :--- | :--- |
| 1 | `/bonsai <skill>` loads the skill, and `/bonsai` lists the catalog | Held, in two halves | The install ran with a scripted model, and the real models ran with the plugin loaded from a folder | An install and a real model in one run | [#73] |
| 2 | A hook runs the launcher by its plugin path, and it is still executable after an install | Held | The hooks need Claude Code 2.1.139 or later | Linux | [#74] |
| 3 | The guard's `ask` and `deny` are honoured in each permission mode and in a subagent | Held, except where not tried | With nobody to answer, `ask` is a refusal | `deny` for a subagent in `auto` mode; `ask` on screen in `bypassPermissions` | [#77] |
| 4 | A session-start hook with no matcher runs again after compaction | Held | By the documentation, the built-in `web-fetch` subagent never gets the standing rules | Automatic compaction | [#74] |
| 5 | A downloaded, unsigned binary runs on macOS without a prompt | **Waiting** | It needs the first published engine | All of it | [#76] |
| 6 | `claude plugin eval` runs cases with the engine present | Held with a condition | The engine sits beside the launcher; `BONSAI_ENGINE` does not reach the hooks | Linux; an engine that `install` put in the cache | [#80] |
| 7 | A page loads a script from the helper server and posts back | Held with a condition | The page's policy lists the helper in `script-src` and in `connect-src`, and the page is not opened from disk | Safari and Firefox; a framework's dev server | [#81] |
| 8 | The helper server listens and a command reaches it, with shell sandboxing on | Held with a condition on macOS, **not run on Linux** | macOS needs `sandbox.network.allowLocalBinding` | `sandbox.excludedCommands`, the documented way on Linux | [#81] |
| 9 | A long poll is held for minutes and its event reaches the agent | Held | Live mode waits with a background command, not with the Monitor tool | An interactive session; longer than six minutes | [#82] |
| 10 | Which browser saves a picture, of what area, size and density | Held: both do | The window only, below the screen's density; the Browser pane also changes colours | A second window size | [#82] |

Every run was made on 2026-12-28 or 2026-12-29 and on macOS, whose version was not recorded. No Claude Code session was run on Linux. "Headless" means `claude -p`. A "scripted model" is a local stand-in for the model API: it records what Claude Code sends and returns prepared replies, while Claude Code, its hooks and its permission handling are real.

## 1. The front door

**Held, in two halves.** Claude Code 2.1.336. Evidence: [#73].

- **How it was run:** the plugin was installed from a branch on GitHub, and with a scripted model `/bonsai` and `/bonsai conventions …` resolved to the installed skills with their arguments. Then the plugin was loaded from a folder with real models, Claude Fable 5.2 and Sonnet 5.5, in headless sessions: `/bonsai` listed the skills, a named skill was loaded with its argument, and an unknown name gave the list. In the eval of [#80], `/bonsai` listed the skills in three runs of three with Haiku, also from a folder.
- **What to know:** a marketplace can be added from a branch, as `groveworklabs/bonsai@<branch>`, so an install can be checked before it reaches `main`.
- **Not tried:** both halves in one run, and an interactive session. Most cases were seen once, which does not show how reliably a model follows the text.

## 2. The launcher in a hook

**Held.** Claude Code 2.1.336. Evidence: [#74].

- **How it was run:** the plugin was installed from a branch on GitHub, and a headless session's debug log shows the session-start hook running the installed launcher by its path and finishing with success. The reviewer repeated the install and found the launcher executable and unchanged.
- **What to know:** the hooks use the form with `args`, so no shell stands between Claude Code and the launcher's executable bit. That form needs Claude Code 2.1.139 or later, which the manifest states.
- **Not tried:** Linux, and an interactive session.

## 3. The guard's answers

**Held, except where not tried.** Claude Code 2.1.336, with a scripted model, and the engine named by `BONSAI_ENGINE`. Evidence: [#77].

- **How it was run:** in each of the modes `default`, `acceptEdits`, `auto`, `bypassPermissions` and `dontAsk`, the agent ran `git reset --hard` over uncommitted work while a rule allowed git commands.
  - With nobody to answer, `ask` stopped the command in all five. With a host program answering, the question reached it in all five: no kept the work, and yes ran the command.
  - `ask` appeared on screen, in a scripted terminal, in `default`, `acceptEdits` and `auto`.
  - `deny` stopped a subagent in the four modes other than `auto`.
- **What to know:**
  - With nobody to answer, the command does not run, and the agent gets the question's text as an error.
  - A subagent is recognised by `agent_id` in the hook's input. `agent_type` is no sign of one, because a main session started with `--agent` has it too.
  - The hook's working folder follows a `cd` from an earlier shell call.
- **Not tried:** `deny` for a subagent in `auto`, which would not start against a scripted model; `auto` with its own classifier deciding, because an allow rule was in place; `ask` on screen in `bypassPermissions` and `dontAsk`; a real model. [#79] has changed the guard since, and reports no new run of this.

## 4. After compaction

**Held.** Claude Code 2.1.336, with a scripted model. Evidence: [#74].

- **How it was run:** in a headless session with a manual `/compact`, the session-start hook ran again, and the next request held the standing rules once. The reviewer reproduced it, and a session resumed twice still held one copy.
- **What to know:** a `general-purpose` subagent got the rules through the subagent-start hook. The built-in `web-fetch` subagent does not: by the documentation, Claude Code runs only hooks from managed settings for it.
- **Not tried:** automatic compaction, which the documentation gives the same `compact` source; Linux; an interactive session.

## 5. The downloaded binary on macOS

**Waiting for the first published engine.** What is known so far is in [#76]. `CONTRIBUTING.md` section 6 says when it is run, and the pull request that adds the engine's checksums records it here.

- **What is known without it:** the linker gives the Apple-silicon binary an ad-hoc signature. The system's own check, `spctl`, rejects it, as it would any binary that is not notarised. The prompt depends on the quarantine attribute, which `curl` did not set: a local build, fetched with `curl` from a server on the same machine, ran from a shell with no prompt.
- **Not tried:** the published binary, the download from GitHub, and the launcher's `install` with either.

## 6. Evals with the engine

**Held with a condition.** Claude Code 2.1.336, Haiku. Evidence: [#80].

- **How it was run:** `make eval` ran one case, `/bonsai`, three times with the plugin and three times without. A wrapper that logged its calls showed the engine running inside the eval.
- **The condition:** the runner passes hooks only a short list of variables and those named `EVAL_*`, so `BONSAI_ENGINE` does not arrive. The engine has to sit beside the launcher, and `make eval` puts it there in a copy of the plugin.
- **What to know:**
  - The cases can sit beside `plugin/` and so stay out of what a user installs.
  - The runner answers no prompt, so an eval cannot show the guard's question reaching a user. With Bash allowed, its trace does show the guard refusing a listed command, by the review of #80.
- **Not tried:** a case that calls the guard, an engine that `install` put in the cache, Linux, and any model but Haiku.

## 7. A page and the helper server

**Held with a condition.** The desktop app 20.3155.2 and Chrome 159.0.8154.113, both run by the owner, and headless Chrome 159. The version of Claude Code was not recorded. Evidence: [#81].

- **How it was run:** `engine/tests/page/serve.sh` served a test page under four content-security policies. In the Browser pane and in Chrome every page did what was expected, and no permission prompt was reported. Further cases ran in headless Chrome only.
- **The conditions:**
  - A page with a content-security policy must list `http://127.0.0.1:<port>` in `script-src` and in `connect-src`. #81 lists the policies for which that is not enough.
  - The server must be given the origin in the address bar. `localhost` and `127.0.0.1` are two origins.
  - The page must be served. One opened from disk has the origin `null`, which the server cannot accept, so its post is refused. The owner decided on 2026-12-29 that the helper server serves a plain HTML file and the project's files it needs ([#54]).
- **What to know:** text outside ASCII reaches the agent as `\uXXXX`, so live mode has to decode what a user types.
- **Not tried:** Safari and Firefox. By WebKit's own tracker, Safari is expected to block an `https` page from calling the helper. The pages came from Python's static file server, not from a framework's dev server, and what they posted was their address, not a snapshot.

## 8. With shell sandboxing on

**Held with a condition on macOS. Not run on Linux.** Claude Code 2.1.336, Haiku 5.5, headless. Evidence: [#81].

- **How it was run:** the server ran in one background command and `curl` in another, with the sandbox on and no way out of it.
- **On macOS:** without a setting the server cannot listen, and `curl` cannot reach a server outside the sandbox. With `sandbox.network.allowLocalBinding` both work. The setting opens more than Bonsai needs: sandboxed commands may then listen on any local address and reach every port on `localhost`.
- **On Linux and WSL2, by the documentation only:** that setting has no effect, because each sandboxed command has a loopback interface of its own. The documented way is `sandbox.excludedCommands`. Its reference says that a call by a full path can stay sandboxed, and Bonsai calls its launcher by a full path, so the exact entry has to be found by trying.
- **What to know:** a headless session does not end while a server it started is running, which was about five minutes.
- **Not tried:** Linux, WSL2 and `sandbox.excludedCommands`.

## 9. The long poll

**Held, as a background command and through the Monitor tool.** Claude Code 2.1.358, Haiku 5.5, headless, with the page in headless Chrome. Evidence: [#82].

- **How it was run:** two sessions waited for a text they had never seen, one by each route. The page posted after six minutes, and each agent reported the text one or two seconds later without being asked. An earlier pair of runs gave the same result.
- **What to know:**
  - Live mode waits with the poll, as a background command. By the documentation it has no time limit in a session the user works in, and a held poll tells the server that the agent is there. A Monitor watch ends after 30 minutes at most, and does not keep the server going.
  - In an unattended session a background command ends after 10 or 30 minutes by default. The agent is told, and can start another.
  - The server's idle time runs while the agent works on an event, because no poll is held then. #54 lists this and what else live mode has to allow for.
- **Not tried:** an interactive session, a session on Linux, and a poll held for longer than six minutes.

## 10. A picture of the page

**Held: both browsers save one.** Claude Code 2.1.358, the desktop app 20.3155.2 and Chrome 159.0.8154.113, run by the owner. Evidence: [#82].

| | Browser pane | Chrome, through Claude's extension |
| :--- | :--- | :--- |
| Saves to disk | Always, into the session's own folder | When asked with `save_to_disk`, into a temporary folder |
| Area | The window, not the whole page | The same, with the mouse pointer drawn in |
| Window, in CSS pixels | 1024 × 768 at density 2 | 1377 × 738 at density 2 |
| Picture, a JPEG | 1211 × 908 | 1377 × 738 |
| Picture pixels for each CSS pixel | 1.18 | 1 |
| `#b00020` on the page | `#a01f27` | `#b00020` |

- **What to know:**
  - A picture cannot stand in for the snapshot. Colours have to come from the snapshot, and a line one screen pixel wide cannot be measured from a picture.
  - The pane's scale is not in the file. It has to be worked out from the window's width.
  - The same should be expected of a mock that is a photograph of a page: taken in the pane, it does not keep the page's colours ([#52]).
  - The documentation promises a saved picture for Chrome only.
- **Not tried:** another window size, another pixel density, Linux, and a Chromium browser other than Chrome.

[#52]: https://github.com/groveworklabs/bonsai/issues/52
[#54]: https://github.com/groveworklabs/bonsai/issues/54
[#73]: https://github.com/groveworklabs/bonsai/pull/73
[#74]: https://github.com/groveworklabs/bonsai/pull/74
[#76]: https://github.com/groveworklabs/bonsai/pull/76
[#77]: https://github.com/groveworklabs/bonsai/pull/77
[#79]: https://github.com/groveworklabs/bonsai/pull/79
[#80]: https://github.com/groveworklabs/bonsai/pull/80
[#81]: https://github.com/groveworklabs/bonsai/pull/81
[#82]: https://github.com/groveworklabs/bonsai/pull/82
