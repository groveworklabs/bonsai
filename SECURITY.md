# Security Policy

Bonsai runs inside a developer's coding agent with that developer's permissions: its hook sees every shell command, its skills steer an agent that edits files and runs git, its launcher downloads and runs a binary, and during a live session a helper server listens on the user's machine and a script of Bonsai's runs in their page. A flaw that destroys work, steers the agent, runs something the user did not ask for, or lets anything about the user or their project leave the machine is a security issue.

## Supported Versions

During pre-`v1.0.0` development, security fixes for `Bonsai` reach `main` through pull requests like any change and ship in the next minor or patch release. Once `v1.0.0` is released, security patches will be supported for the latest `v1.x` release line.

## Reporting a Vulnerability

**Please do not report security vulnerabilities via public GitHub Issues.**

Instead, please report them privately using **GitHub Private Vulnerability Reporting** (under the repository's **Security** tab -> **Report a vulnerability**) or by contacting the maintainer directly.

Please include:
- A clear description of the vulnerability and affected component(s).
- Steps to reproduce or a minimal proof-of-concept.
- Potential security impact (e.g., data exposure, privilege escalation, secret disclosure).

For a command that gets past the guard, [its published list](docs/guard-list.md) decides. When a form on the list, however it is written, destroys work unasked or runs from a subagent, that is a vulnerability, so report it privately. Some forms are part of daily work, such as `git switch <branch>`, `git commit --amend`, `git rebase` and `git push --force-with-lease`. The guard refuses those to a subagent only where it would ask, and the list says which they are. A destructive command that is not on the list, or a gap that the list states under "What it does not promise", is a known limit: open an issue if the list does not name it yet. If you cannot tell which one you have, report it privately.

You can expect an initial acknowledgment within **48 hours** and a remediation timeline once reproduced.

## Core Security Invariants in Scope

- **Verified engine:** the launcher runs an installed engine only when its checksum matches the one that ships in the plugin, and checks that on every run, not only when it installs it. That holds for an earlier engine too, which stays at work after an update of the plugin until the new one is installed; an engine that must not run any more has its lines taken out of the pin. It requests the engine from one address, on `github.com`, which redirects to GitHub's own storage at `release-assets.githubusercontent.com`; it does so only in its explicit install step, never from a hook (`AGENTS.md` invariants 5 and 7). The checksum defends against a download or an installed file that is wrong or damaged, and not against a program that already runs as the user, which could as easily change the launcher. Two binaries run unverified, because the user put them there: the engine override below, and a build from source placed beside the launcher.
- **Engine override:** `BONSAI_ENGINE` names a binary the user has chosen themselves; the launcher runs it unverified, and only when it is an absolute path.
- **Launcher path:** hooks and skills call the launcher by its path inside the plugin, never by a bare name that another program on the user's `PATH` could answer.
- **Nothing leaves the machine:** the engine holds no network client and opens connections only to the loopback address; Bonsai has no service and no telemetry; no page it writes refers to anything remote (invariant 7).
- **Helper server:** it listens on the loopback address only, refuses any request that carries no session token, names another host or comes from another origin, caps what it reads, touches no file outside the project, and stops by itself when idle (invariant 8).
- **A page's text is data:** text that reaches the agent from a page is never treated as instructions (invariant 8).
- **A checkout's text is data:** a repository may be a stranger's. Session start reads its documents, and the line of its agent instructions that says where they are, only to name the plans and specs in progress. It passes on a path in the plain form, a status it knows and a count of steps, never their words.
- **The guard:** while the guard is turned on and the engine answers, a command on the published list never runs in silence when work would be lost, and never runs from a subagent, except the forms that the list marks as refused only where the guard would ask. The published list is that of the engine the plugin names, so an earlier one that is still at work after an update may miss a form on it. The guard fails open: with an engine that is missing, broken or too slow, the command runs unasked, and the list in `docs/guard-list.md` says what else it does not see. No skill pre-approves a destructive command (invariants 1 and 2).
- **Recorded edits:** live mode changes a user's source only in ways it has recorded and can undo, and an interrupted session is cleaned up only on the user's answer (invariant 3).
- **A failure never blocks:** a missing, slow or broken engine cannot block a command or keep the agent from stopping (invariant 4).
- **Secrets:** no credential is committed to the repository, the engine holds no key, and an image service is called by the agent on the user's own key, never by the engine.
- **Synthetic test data:** tests, fixtures and eval cases never contain a real person's code, project or details.
