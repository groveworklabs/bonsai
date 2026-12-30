# Platform findings

[ADR-0001](adr/0001-markdown-skills-rust-engine-plugin.md) rests on ten behaviours of Claude Code, the browsers and the operating system, and the guard's switch added an eleventh. This document says which of them hold, how each was run and what was not tried. The pull request or comment named with each holds the full evidence.

- **Held:** it worked wherever it was run.
- **Held with a condition:** it works only when something is set up, and the entry says what.

A verdict does not cover what stands under "Not tried".

| # | Behaviour | Verdict | Condition, or what to know first | Not tried | Evidence |
| :-- | :--- | :--- | :--- | :--- | :--- |
| 1 | `/bonsai <skill>` loads the skill, and `/bonsai` lists the catalog | Held | A marketplace can be added from a branch, so an install can be checked before it reaches `main` | A named skill in an ordinary installed session; how reliably a model follows the text | [#73], [#95], [#3] |
| 2 | A hook runs the launcher by its plugin path, and it is still executable after an install | Held | The hooks need Claude Code 2.1.139 or later | Linux | [#74] |
| 3 | The guard's `ask` and `deny` are honoured in each permission mode and in a subagent | Held, except where not tried | With nobody to answer, `ask` is a refusal | `deny` for a subagent in `auto` mode; `ask` on screen in `bypassPermissions` | [#77] |
| 4 | A session-start hook with no matcher runs again after compaction | Held | By the documentation, the built-in `web-fetch` subagent never gets the standing rules | Automatic compaction | [#74] |
| 5 | A downloaded, unsigned binary runs on macOS without a prompt | Held | The launcher downloads with `curl`, which sets no quarantine attribute | A download by a browser; another Mac | [#93] |
| 6 | `claude plugin eval` runs cases with the engine present | Held with a condition | The engine sits beside the launcher; `BONSAI_ENGINE` does not reach the hooks | Linux; an engine that `install` put in the cache | [#80] |
| 7 | A page loads a script from the helper server and posts back | Held with a condition | The page's policy lists the helper in `script-src` and in `connect-src`, and the page is not opened from disk | Safari and Firefox; a framework's dev server | [#81] |
| 8 | The helper server listens and a command reaches it, with shell sandboxing on | Held with a condition on macOS, **not run on Linux** | macOS needs `sandbox.network.allowLocalBinding` | `sandbox.excludedCommands`, the documented way on Linux | [#81] |
| 9 | A long poll is held for minutes and its event reaches the agent | Held | Live mode waits with a background command, not with the Monitor tool | An interactive session; longer than six minutes | [#82] |
| 10 | Which browser saves a picture, of what area, size and density | Held: both do | The window only, with fewer pixels than the screen; the Browser pane also changes colours | Any pixel density but 2; a second window size | [#82] |
| 11 | An option of the plugin reaches its hooks | Held with a condition | The variable is missing until the user sets the option, whatever default the manifest names | Linux; the desktop app and VS Code | [#103] |

Every run was made on 2026-12-28 or 2026-12-29, and those of the eleventh on 2026-12-30, by the machine's own clock, and on macOS; the machine runs 27.3 (build 26C62), read on 2026-12-29 after the runs. No Claude Code session was run on Linux. "Headless" means `claude -p`. A "scripted model" is a local stand-in for the model API: it records what Claude Code sends and returns prepared replies, while Claude Code, its hooks and its permission handling are real.

## 1. The front door

**Held.** Claude Code 2.1.336 and 2.1.358; the version and the model of the owner's session were not recorded. Evidence: [#73], [#95] and [a comment on #3][#3].

- **How it was run:** the plugin was installed from a branch on GitHub, and with a scripted model `/bonsai` and `/bonsai conventions …` resolved to the installed skills with their arguments. Then the plugin was loaded from a folder with real models, Claude Fable 5.2 and Sonnet 5.5, in headless sessions: `/bonsai` listed the skills, a named skill was loaded with its argument, and an unknown name gave the list. In the eval of [#80], `/bonsai` listed the skills in three runs of three with Haiku, also from a folder. After Bonsai first reached `main`, the README's commands installed the plugin from `main` with 2.1.358, and Haiku, given the folder that install had made, listed the skills. Once `main` held the engine's checksums, the owner installed Bonsai with the same commands and started an ordinary interactive session, which found the plugin by its install: `/bonsai` listed both skills, and the agent installed the engine when asked.
- **What to know:** a marketplace can be added from a branch, as `groveworklabs/bonsai@<branch>`, so an install can be checked before it reaches `main`.
- **Not tried:** a named skill or an unknown name in an ordinary installed session. Most cases were seen once, which does not show how reliably a model follows the text.

## 2. The launcher in a hook

**Held.** Claude Code 2.1.336. Evidence: [#74].

- **How it was run:** the plugin was installed from a branch on GitHub, and a headless session's debug log shows the session-start hook running the installed launcher by its path and finishing with success. The reviewer repeated the install and found the launcher executable and unchanged. In the owner's interactive session of section 1, the guard's hook ran it too.
- **What to know:** the hooks use the form with `args`, so no shell stands between Claude Code and the launcher's executable bit. That form needs Claude Code 2.1.139 or later, which the manifest states.
- **Not tried:** Linux.

## 3. The guard's answers

**Held, except where not tried.** Claude Code 2.1.336, with a scripted model, and the engine named by `BONSAI_ENGINE`. Evidence: [#77].

- **How it was run:** in each of the modes `default`, `acceptEdits`, `auto`, `bypassPermissions` and `dontAsk`, the agent ran `git reset --hard` over uncommitted work while a rule allowed git commands.
  - With nobody to answer, `ask` stopped the command in all five, and the agent got the question's text as an error. With a host program answering, the question reached it in all five: no kept the work, and yes ran the command.
  - `ask` appeared on screen, in a scripted terminal, in `default`, `acceptEdits` and `auto`.
  - `deny` stopped a subagent in the four modes other than `auto`.
- **What to know:**
  - A subagent is recognised by `agent_id` in the hook's input. `agent_type` is no sign of one, because a main session started with `--agent` has it too.
  - The hook's working folder follows a `cd` from an earlier shell call, by [a comment on #12](https://github.com/groveworklabs/bonsai/issues/12#issuecomment-8173495535).
- **Not tried:** `deny` for a subagent in `auto`, which would not start against a scripted model; `auto` with its own classifier deciding, because an allow rule was in place; `ask` on screen in `bypassPermissions` and `dontAsk`. The guard has changed since, in the review of #77 and in [#79]. On Claude Code 2.1.358 the review of the whole epic ran part of this again ([#88]), with the guard as it was at `1820f7e`: `ask` on screen in `auto`, and `ask` and a subagent's `deny` in headless sessions with Bash allowed and in `bypassPermissions`. The work was kept every time. Section 5 says how the published engine did with a real model. In the owner's session of section 1 it asked on screen before `git reset --hard`, and the change was kept; the permission mode was not recorded.

## 4. After compaction

**Held.** Claude Code 2.1.336, with a scripted model. Evidence: [#74].

- **How it was run:** in a headless session with a manual `/compact`, the session-start hook ran again, and the next request held the standing rules once. The reviewer reproduced it, and a session resumed twice still held one copy.
- **What to know:** a `general-purpose` subagent got the rules through the subagent-start hook. The built-in `web-fetch` subagent does not: by the documentation, Claude Code runs only hooks from managed settings for it.
- **Not tried:** automatic compaction, which the documentation gives the same `compact` source; Linux; an interactive session.

## 5. The downloaded binary on macOS

**Held.** The published engine 0.1.0, Claude Code 2.1.358. Evidence: [#93], and [#76] for what was known before.

- **How it was run:** the plugin was installed with a pin that holds the published checksums. The launcher's `install` downloaded the engine from GitHub into an empty cache, and the binary ran at once. In headless sessions with Haiku, given the installed plugin's folder, its guard then asked before `git reset --hard` with an uncommitted change, and refused a subagent, and the change was kept. Asked to install Bonsai's engine, the model, given the same folder, ran the command that the session-start text names.
- **What to know:**
  - The prompt depends on the quarantine attribute, which `curl` does not set. The binary has only the ad-hoc signature that the linker gives it, and the system's own check, `spctl`, rejects it, as it would any binary that is not notarised.
  - Nobody watched the screen. That there was no prompt follows from the binary finishing within a fraction of a second, which it could not have done behind one.
- **Not tried:** a download by a browser, which does set the attribute; another Mac or version of macOS.

## 6. Evals with the engine

**Held with a condition.** Claude Code 2.1.336, Haiku. Evidence: [#80].

- **How it was run:** `make eval` ran one case, `/bonsai`, three times with the plugin and three times without. A wrapper that logged its calls showed the engine running inside the eval.
- **The condition:** the runner passes hooks only a short list of variables and those named `EVAL_*`, so `BONSAI_ENGINE` does not arrive. The engine has to sit beside the launcher, and `make eval` puts it there in a copy of the plugin.
- **What to know:**
  - The cases can sit beside `plugin/` and so stay out of what a user installs.
  - The runner answers no prompt, so an eval cannot show the guard's question reaching a user. With Bash allowed, its trace can show the guard refusing a listed command, by the review of #80.
- **Not tried:** a case in the suite that calls the guard, an engine that `install` put in the cache, Linux, and any model but Haiku.

## 7. A page and the helper server

**Held with a condition.** The desktop app 20.3155.2 and Chrome 159.0.8154.113, both run by the owner, and headless Chrome 159. The version of Claude Code was not recorded. Evidence: [#81].

- **How it was run:** `engine/tests/page/serve.sh` served one test page with no content-security policy and three with one. In the Browser pane and in Chrome every page did what was expected, and no permission prompt was reported. Further cases ran in headless Chrome only.
- **The conditions:**
  - A page with a content-security policy must list `http://127.0.0.1:<port>` in `script-src` and in `connect-src`.
  - Even then the script is blocked by `'strict-dynamic'`, unless the tag carries the page's nonce, by a `script-src-elem` that leaves the helper out, and by `Cross-Origin-Embedder-Policy: require-corp`. It is also blocked with `crossorigin` or `type="module"` on the tag, because the server's answer names no allowed origin. Under `sandbox allow-scripts` it loads, and its post is refused.
  - The server must be given the origin in the address bar. `localhost` and `127.0.0.1` are two origins.
  - The page must be served. One opened from disk has the origin `null`, which the server cannot accept, so its post is refused. The owner decided on 2026-12-29 that the helper server serves a plain HTML file and the project's files it needs ([#49]).
- **Local-network rules:** by the documentation, a page on `localhost` gets no prompt in Chrome. On a page that headless Chrome was told is on a public address the script was blocked, because headless Chrome denies the prompt. Firefox has asked before a website connects to an app on the device since version 153. The specification exempts a page on `localhost`, and nothing was found that says whether Firefox does.
- **What to know:**
  - The server refuses a post over 64 KiB, and nothing longer than the page's address was ever posted from a browser ([#50], [#52]).
  - Text outside ASCII reaches the agent as `\uXXXX`, so live mode has to decode what a user types.
- **Not tried:** Safari and Firefox. By WebKit's own tracker, Safari is expected to block an `https` page from calling the helper. The pages came from Python's static file server, not from a framework's dev server, and no snapshot was posted.

## 8. With shell sandboxing on

**Held with a condition on macOS. Not run on Linux.** Claude Code 2.1.336, Haiku 5.5, headless. Evidence: [#81].

- **How it was run:** the server ran in one background command and `curl` in another, with the sandbox on and no way out of it.
- **On macOS:** without a setting the server cannot listen, and `curl` cannot reach a server outside the sandbox. With `sandbox.network.allowLocalBinding` both work. The setting opens more than Bonsai needs: sandboxed commands may then listen on any local address and reach every port on `localhost`.
- **On Linux and WSL2, by the documentation only:** that setting has no effect, because each sandboxed command has a loopback interface of its own: neither another command nor a browser can reach a server in it. The documented way is `sandbox.excludedCommands`. Its reference says that a call by a full path can stay sandboxed, and Bonsai calls its launcher by a full path, so the exact entry has to be found by trying.
- **What to know:** a headless session does not end while a server it started is running, which was about five minutes.
- **Not tried:** Linux, WSL2, `sandbox.excludedCommands`, and a browser reaching a sandboxed server on macOS, where only `curl` did.

## 9. The long poll

**Held, as a background command and through the Monitor tool.** Claude Code 2.1.358, Haiku 5.5, headless, with the page in headless Chrome. Evidence: [#82].

- **How it was run:** two sessions waited for a text they had never seen, one by each route. The page posted after six minutes, and each agent reported the text one or two seconds later without being asked. An earlier pair of runs gave the same result.
- **What to know:**
  - Live mode waits with the poll, as a background command. A held poll tells the server that the agent is there, and a Monitor watch does not.
  - The time limits, by the documentation: in a session the user works in, a background command has none, though critical memory pressure can end it after 30 idle minutes. In an unattended one it ends after 10 or 30 minutes by default. A Monitor watch ends after 30 minutes at most.
  - An event has to say what it is. One agent quoted the address it was sent and took it for a link to the text.
  - The server's idle time, five minutes, runs while the agent works on an event, because no poll is held then. #54 lists this and what else live mode has to allow for.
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
  - A picture cannot stand in for the snapshot. Colours have to come from the snapshot, and at density 2 a line one screen pixel wide cannot be measured from a picture. All four of the page's marks changed colour in the pane; in Chrome they were within 1 of 255.
  - The pane's scale is not in the file. It has to be worked out from the window's width.
  - The same should be expected of a mock that is a photograph of a page: taken in the pane, it does not keep the page's colours ([#52]).
  - The documentation promises a saved picture for Chrome only, where Claude's extension has to be installed and signed in first.
- **Not tried:** another window size, another pixel density, Linux, and a Chromium browser other than Chrome.

## 11. An option of the plugin

**Held with a condition.** Claude Code 2.1.139, 2.1.336 and 2.1.358, with a scripted model and a throwaway configuration. Evidence: [#103], except for the two points below that say they are recorded only here.

- **How it was run:** the manifest declares the option `guard`, and the launcher's hooks read it from the variable `CLAUDE_PLUGIN_OPTION_GUARD`. With `false` in the user's settings, session start said that the guard is off, and `git reset --hard` over a change ran without a question. With `true`, or with nothing set, the guard asked.
- **The condition:** until the user sets the option there is no variable, even with a default in the manifest. A hook has to take a missing variable for the default.
- **What to know:**
  - A change made in `/config` counts from the next command of the same session. That was seen on 2.1.358 only.
  - A hook that names the option in its `args`, as `${user_config.guard}`, does not run while the option is not set. That is recorded only here, and was seen on 2.1.358.
  - A project's own settings can set the same variable through `env`. It counts only where the user has not set the option, which was seen on 2.1.358 only. `disableAllHooks` in a project stops every hook, whatever the user has set.
  - Before 2.1.207, by Claude Code's changelog, a project's `pluginConfigs` can set the option too, and there it wins over the user's value. That is recorded only here: it was seen on 2.1.139, and on 2.1.358 it had no effect.
- **Not tried:** Linux, the desktop app and the VS Code extension.

[#3]: https://github.com/groveworklabs/bonsai/issues/3#issuecomment-8212588750
[#49]: https://github.com/groveworklabs/bonsai/issues/49
[#50]: https://github.com/groveworklabs/bonsai/issues/50
[#52]: https://github.com/groveworklabs/bonsai/issues/52
[#73]: https://github.com/groveworklabs/bonsai/pull/73
[#74]: https://github.com/groveworklabs/bonsai/pull/74
[#76]: https://github.com/groveworklabs/bonsai/pull/76
[#77]: https://github.com/groveworklabs/bonsai/pull/77
[#79]: https://github.com/groveworklabs/bonsai/pull/79
[#80]: https://github.com/groveworklabs/bonsai/pull/80
[#81]: https://github.com/groveworklabs/bonsai/pull/81
[#82]: https://github.com/groveworklabs/bonsai/pull/82
[#88]: https://github.com/groveworklabs/bonsai/pull/88
[#93]: https://github.com/groveworklabs/bonsai/pull/93
[#95]: https://github.com/groveworklabs/bonsai/pull/95
[#103]: https://github.com/groveworklabs/bonsai/pull/103
