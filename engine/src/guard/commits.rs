//! The listed forms that lose commits, stashes or worktrees, and what any call of git does to the branches that a later
//! form rests on.

use super::Fetched;
use super::forms::{Call, Destroys, Form, Given, Push, Rebase, branch, hides_word, is, split};
use crate::shell::UNKNOWN;

/// Options of `git rebase` with which it still leaves a branch alone that stands on its upstream.
const QUIET: [&str; 16] = [
    "--quiet",
    "--verbose",
    "--stat",
    "--no-stat",
    "--autostash",
    "--no-autostash",
    "--verify",
    "--no-verify",
    "--merge",
    "--apply",
    "--fork-point",
    "--no-fork-point",
    "--update-refs",
    "--no-update-refs",
    "--keep-base",
    "--no-keep-base",
];

/// The form that a call of git is, beside what it does to files.
pub(super) fn form(subcommand: &str, arguments: &[&str], settings: bool) -> Option<Form> {
    match subcommand {
        "reset" => {
            let (mode, to) = reset(arguments)?;
            let mode = mode?;
            let name = ["git reset --hard", "git reset --merge", "git reset --keep"]
                .into_iter()
                .find(|name| name.ends_with(mode))?;
            // A subagent is refused the first two for what they do to files.
            Some(commits(name, &[], to))
        }
        "checkout" => {
            let given = checkout(&split(arguments).0);
            let name = given.value("B", "")?;
            Some(commits(
                "git checkout -B",
                &[name],
                given.words.first().copied().unwrap_or("HEAD"),
            ))
        }
        "switch" => {
            let given = switch(&split(arguments).0);
            let name = given.value("C", "--force-create")?;
            Some(commits(
                "git switch -C",
                &[name],
                given.words.first().copied().unwrap_or("HEAD"),
            ))
        }
        "branch" => branches(arguments),
        "worktree" => worktree(arguments),
        "stash" => {
            let given = stash(arguments);
            let (first, rest) = given.words.split_first()?;
            let which = match *first {
                "drop" => Some(rest.first().copied().unwrap_or("0")),
                "clear" => None,
                _ => return None,
            };
            Some(Form {
                name: if which.is_some() {
                    "git stash drop"
                } else {
                    "git stash clear"
                },
                maybe: which.is_some_and(hides_word),
                destroys: Destroys::Stashes(which.map(str::to_owned)),
                ordinary: false,
            })
        }
        "commit" => {
            let given = commit(arguments);
            // Here `-n` is another option.
            let dry = given.has("", "--dry-run");
            (given.has("", "--amend") && !dry).then_some(Form {
                name: "git commit --amend",
                destroys: Destroys::Amended,
                maybe: false,
                ordinary: true,
            })
        }
        "rebase" => Some(Form {
            name: "git rebase",
            destroys: Destroys::Rebased(rebase(arguments)?),
            maybe: false,
            ordinary: true,
        }),
        "push" => push(arguments),
        _ => always(subcommand, arguments, settings),
    }
}

/// The form in which these branches leave their commits, or `HEAD`'s when there are none, for another commit.
fn commits(name: &'static str, branches: &[&str], to: &str) -> Form {
    Form {
        name,
        maybe: branches.iter().any(|name| hides_word(name)),
        destroys: Destroys::Commits {
            branches: branches.iter().map(|name| (*name).to_owned()).collect(),
            to: Some(branch(to).to_owned()),
        },
        ordinary: true,
    }
}

/// The mode of a `git reset` and where it goes, when it takes no paths.
fn reset<'a>(arguments: &[&'a str]) -> Option<(Option<&'static str>, &'a str)> {
    let (before, after) = split(arguments);
    let given = Given::new(&before, "", &["--pathspec-from-file"]);
    if given.words.len() > 1 || after.is_some_and(|paths| !paths.is_empty()) {
        return None;
    }
    let modes = ["--hard", "--merge", "--keep", "--soft", "--mixed"];
    let mut options = given.options.iter().rev();
    let mode = options.find_map(|(name, _)| modes.into_iter().find(|mode| is(name, mode)));
    Some((mode, given.words.first().copied().unwrap_or("HEAD")))
}

fn checkout<'a>(before: &[&'a str]) -> Given<'a> {
    Given::new(
        before,
        "bB",
        &["--orphan", "--conflict", "--pathspec-from-file"],
    )
}

fn switch<'a>(before: &[&'a str]) -> Given<'a> {
    Given::new(
        before,
        "cC",
        &["--create", "--force-create", "--orphan", "--conflict"],
    )
}

fn stash<'a>(arguments: &[&'a str]) -> Given<'a> {
    let (before, after) = split(arguments);
    let mut given = Given::new(&before, "m", &["--message", "--pathspec-from-file"]);
    // What stands after a `--` is a path, unless a subcommand stands before it.
    if !given.words.is_empty() {
        given.words.extend(after.unwrap_or_default());
    }
    given
}

fn commit<'a>(arguments: &[&'a str]) -> Given<'a> {
    Given::new(
        &split(arguments).0,
        "mFCct",
        &[
            "--message",
            "--file",
            "--author",
            "--date",
            "--reuse-message",
            "--reedit-message",
            "--template",
            "--fixup",
            "--squash",
            "--cleanup",
            "--trailer",
            "--pathspec-from-file",
        ],
    )
}

/// What a call of `git branch` does to the branches it names.
enum Change<'a> {
    Deletes(Vec<&'a str>),
    /// Makes a branch at a commit, or moves it there with force.
    Points(&'a str, &'a str),
    /// Gives a branch another name, or copies it.
    Renames {
        from: Option<&'a str>,
        to: &'a str,
        copies: bool,
    },
    /// Takes away branches of remotes that this clone knows.
    Forgets,
}

/// Reads a call of `git branch`, and says whether it is forced.
fn branch_change<'a>(arguments: &[&'a str]) -> Option<(Change<'a>, bool)> {
    let (before, after) = split(arguments);
    let names = [
        "--set-upstream-to",
        "--contains",
        "--no-contains",
        "--merged",
        "--no-merged",
        "--points-at",
        "--sort",
        "--format",
    ];
    let given = Given::new(&before, "u", &names);
    let words = [given.words.as_slice(), &after.unwrap_or_default()].concat();
    let forced = given.has("f", "--force");
    let any = |letter: &str| given.options.iter().any(|(name, _)| *name == letter);
    let deletes = any("D") || given.has("d", "--delete");
    if given.has("r", "--remotes") {
        return deletes.then_some((Change::Forgets, true));
    }
    if deletes {
        return Some((Change::Deletes(words), forced || any("D")));
    }
    let copies = any("C") || given.has("c", "--copy");
    if copies || any("M") || given.has("m", "--move") {
        let (to, from) = words.split_last()?;
        let from = from.first().copied();
        let change = Change::Renames { from, to, copies };
        return Some((change, forced || any("M") || any("C")));
    }
    // Any of the others lists branches or sets what one follows.
    let lists = names.iter().any(|name| given.has("u", name))
        || given.has("l", "--list")
        || given.has("a", "--all")
        || given.has("", "--edit-description")
        || given.has("", "--unset-upstream")
        || given.has("", "--show-current");
    let name = words.first().filter(|_| !lists)?;
    let to = words.get(1).copied().unwrap_or("HEAD");
    Some((Change::Points(name, to), forced))
}

fn branches(arguments: &[&str]) -> Option<Form> {
    match branch_change(arguments)? {
        (_, false) | (Change::Forgets, _) => None,
        (Change::Deletes(names), _) => Some(Form {
            name: "git branch -D",
            maybe: names.iter().any(|name| hides_word(name)),
            destroys: Destroys::Commits {
                branches: names.into_iter().map(str::to_owned).collect(),
                to: None,
            },
            ordinary: false,
        }),
        (Change::Points(name, to), _) => Some(commits("git branch -f", &[name], to)),
        (Change::Renames { from, to, copies }, _) => {
            let name = if copies {
                "git branch -C"
            } else {
                "git branch -M"
            };
            Some(commits(name, &[to], from.unwrap_or("HEAD")))
        }
    }
}

fn worktree(arguments: &[&str]) -> Option<Form> {
    let (before, after) = split(arguments);
    let given = Given::new(&before, "bB", &["--reason"]);
    let words = [given.words.as_slice(), &after.unwrap_or_default()].concat();
    match *words.first()? {
        "remove" => {
            let path = words.get(1)?;
            Some(Form {
                name: "git worktree remove",
                maybe: false,
                destroys: Destroys::Worktree {
                    path: (*path).to_owned(),
                    forced: given.has("f", "--force"),
                },
                ordinary: false,
            })
        }
        "add" => {
            let name = given.value("B", "")?;
            let to = words.get(2).copied().unwrap_or("HEAD");
            Some(commits("git worktree add -B", &[name], to))
        }
        _ => None,
    }
}

fn rebase(arguments: &[&str]) -> Option<Rebase> {
    let given = rebase_words(arguments);
    let goes_on = [
        "--continue",
        "--abort",
        "--skip",
        "--quit",
        "--edit-todo",
        "--show-current-patch",
    ];
    if goes_on.iter().any(|option| given.has("", option)) {
        return None;
    }
    let mut words = given.words.iter().map(|word| branch(word).to_owned());
    let root = given.has("", "--root");
    // The last one counts.
    let last = |on: &str, off: &str| {
        given.options.iter().rev().find_map(|(name, _)| {
            let turns_on = is(name, on);
            (turns_on || is(name, off)).then_some(turns_on)
        })
    };
    let quiet = |name: &str| {
        ["q", "v", "n", "m"].contains(&name) || QUIET.iter().any(|option| is(name, option))
    };
    let named = if root { None } else { words.next() };
    let keeps = last("--keep-base", "--no-keep-base") == Some(true);
    let forks = last("--fork-point", "--no-fork-point");
    Some(Rebase {
        forks: forks.or((root || keeps || named.is_some()).then_some(false)),
        // The one that it takes with no name.
        upstream: named.filter(|name| !["@{u}", "@{upstream}"].contains(&name.as_str())),
        onto: given.value("", "--onto").map(|to| branch(to).to_owned()),
        branch: words.next(),
        root,
        stays: given.options.iter().all(|(name, _)| quiet(name)),
        updates: last("--update-refs", "--no-update-refs"),
        keeps,
    })
}

fn rebase_words<'a>(arguments: &[&'a str]) -> Given<'a> {
    let (before, after) = split(arguments);
    let names = [
        "--onto",
        "--strategy",
        "--strategy-option",
        "--exec",
        "--empty",
        "--whitespace",
        "--trailer",
    ];
    let mut given = Given::new(&before, "sXxC", &names);
    given.words.extend(after.unwrap_or_default());
    given
}

fn push_words<'a>(before: &[&'a str]) -> Given<'a> {
    Given::new(
        before,
        "o",
        &[
            "--repo",
            "--receive-pack",
            "--exec",
            "--push-option",
            "--recurse-submodules",
        ],
    )
}

fn push(arguments: &[&str]) -> Option<Form> {
    let (before, after) = split(arguments);
    let given = push_words(&before);
    if given.dry() {
        return None;
    }
    let mut words = [given.words.as_slice(), &after.unwrap_or_default()].concat();
    if let Some(remote) = given.value("", "--repo").filter(|_| words.is_empty()) {
        words.push(remote);
    }
    let forced = given.has("f", "--force");
    let leased = given.has("", "--force-with-lease");
    let deletes = given.has("d", "--delete");
    // Alone, a colon names the branches that both sides have.
    let goes = |start: char| {
        let mut places = words.iter().skip(1);
        places.any(|word| word.len() > 1 && word.starts_with(start))
    };
    let mirrors = given.has("", "--mirror");
    let prunes = given.has("", "--prune");
    let name = if deletes || (goes(':') && !forced) {
        "git push --delete"
    } else if mirrors {
        "git push --mirror"
    } else if prunes {
        "git push --prune"
    } else if forced || goes('+') {
        "git push --force"
    } else if leased {
        "git push --force-with-lease"
    } else {
        return None;
    };
    let leased = name.ends_with("lease");
    let lease = |(name, value): &(&str, Option<&str>)| {
        let value = value.filter(|_| is(name, "--force-with-lease"))?;
        let (name, commit) = value.split_once(':').unzip();
        // All of it may be in a variable.
        let commit = commit.or(value.contains(UNKNOWN).then_some(value));
        Some((name.unwrap_or(value).to_owned(), commit.map(str::to_owned)))
    };
    let leases = given.options.iter().filter_map(lease).collect();
    // Of the others, only these go with force.
    if !(forced || deletes || leased) {
        let mut at = 0;
        words.retain(|word| {
            at += 1;
            at == 1 || word.starts_with(['+', ':'])
        });
    }
    let several = ["--all", "--branches", "--tags"];
    Some(Form {
        name,
        maybe: false,
        destroys: Destroys::Pushed(Push {
            all: mirrors || prunes || several.iter().any(|option| given.has("", option)),
            words: words.into_iter().map(str::to_owned).collect(),
            deletes,
            leased,
            leases,
        }),
        ordinary: leased,
    })
}

/// The forms that are asked about whatever the repository holds.
fn always(subcommand: &str, arguments: &[&str], settings: bool) -> Option<Form> {
    const UNREACHED: &str = "destroy the commits and files that no branch, tag or reflog entry reaches, which git \
                             could still bring back";
    const REFLOG: &str =
        "destroy entries of the reflog, which are the way back to a commit that no branch has";
    const REWRITES: &str = "rewrite every commit it goes over, on every branch it is given";
    let given = Given::new(&split(arguments).0, "", &["--expire"]);
    let first = given.words.first().copied();
    // The date with which git runs this by itself.
    let kept = ["never", "2.weeks.ago"];
    let prunes = given
        .value("", "--prune")
        .is_some_and(|date| !kept.contains(&date));
    let (name, what) = match (subcommand, first) {
        ("filter-branch", _) => ("git filter-branch", REWRITES),
        ("filter-repo", _) if !given.has("", "--analyze") => ("git filter-repo", REWRITES),
        ("reflog", Some("expire")) => ("git reflog expire", REFLOG),
        ("reflog", Some("delete")) => ("git reflog delete", REFLOG),
        ("reflog", Some("drop")) => ("git reflog drop", REFLOG),
        ("gc", _) if prunes || settings => ("git gc --prune=now", UNREACHED),
        ("prune", _) => ("git prune", UNREACHED),
        _ => return None,
    };
    (!given.dry()).then_some(Form {
        name,
        destroys: Destroys::Always(what),
        maybe: false,
        ordinary: false,
    })
}

/// The name with which a push gives every branch.
pub(super) const EVERY: &str = "refs/heads/*";

/// What a command does to the branches, as far as its words tell.
#[derive(Debug)]
pub(super) enum Act {
    /// Makes a repository in this folder, unless there is one.
    Starts,
    /// Puts a new commit on top, or in the place of the last one.
    Commits {
        amends: bool,
        /// There may be more than one.
        several: bool,
    },
    /// Mixes the files of these commits into those in the folder, or of any commit when there are none.
    Brings(Vec<String>),
    /// Brings a branch on, or `HEAD`'s, and it then holds the commits of these names too.
    Advances {
        branch: Option<String>,
        holds: Vec<String>,
    },
    /// Puts new commits in the place of those of `HEAD`'s branch.
    Rebases(Rebase),
    /// Brings `HEAD`'s branch on, or rebases it onto the commit of this name. With no answer here, a setting says which.
    Pulls {
        rebases: Option<bool>,
        /// The same as for a rebase.
        updates: Option<bool>,
        onto: String,
    },
    /// Goes on with a rebase, which moves its branch when it ends. `HEAD` is then where the guard does not follow it.
    Resumes,
    /// Puts `HEAD`, and the branch it is on, at a commit. When it `keeps` what it leaves, that is a change in the folder.
    Resets {
        to: String,
        keeps: bool,
    },
    /// Puts a branch or a tag at a commit.
    Points {
        name: String,
        to: String,
        switches: bool,
    },
    Switches {
        to: String,
        detaches: bool,
    },
    Renames {
        from: Option<String>,
        to: String,
        copies: bool,
    },
    Deletes(Vec<String>),
    /// Fetches these branches, or all when there are none.
    Fetches(Vec<String>),
    /// Takes branches of remotes away, or tags.
    Forgets {
        tags: bool,
    },
    /// Gives a remote the commits of these names.
    Pushes(Vec<String>),
    /// Deletes branches of a remote, and what this clone knows of them, by these full names.
    Unpushes(Vec<String>),
    /// Puts a stash on top of the others, when there is anything to stash.
    Stashes {
        /// Files that git ignores too.
        ignored: bool,
    },
    /// Takes a stash off the list, or all of them with no name. One that stays has its changes in the folder again.
    Unstashes {
        which: Option<String>,
        drops: bool,
    },
    /// Makes a branch follow another one.
    Follows,
    /// Puts a worktree in another folder.
    Moves,
    /// Leaves `HEAD` where the guard does not follow it.
    Strays,
}

impl Act {
    /// Whether it puts the files of the commit in the folder where it leaves `HEAD`.
    pub(super) fn lays_files(&self) -> bool {
        match self {
            Self::Resets { keeps, .. } => !keeps,
            Self::Points { switches, .. } => *switches,
            Self::Switches { .. } | Self::Resumes | Self::Strays => true,
            _ => false,
        }
    }

    /// Whether it changes which files git tracks and ignores in the folder.
    pub(super) fn changes_files(&self) -> bool {
        self.lays_files() || matches!(self, Self::Brings(_) | Self::Rebases(_))
    }
}

/// Whether a setting with this value is off.
pub(super) fn is_no(value: &str) -> bool {
    let no = ["", "false", "no", "off", "0"];
    no.iter().any(|no| value.eq_ignore_ascii_case(no))
}

/// The name of a branch in full.
pub(super) fn full(name: &str) -> String {
    let name = name.strip_prefix("refs/").unwrap_or(name);
    let name = name.strip_prefix("heads/").unwrap_or(name);
    format!("refs/heads/{name}")
}

/// What a call of git does to the branches.
pub(super) fn acts(call: &Call) -> Vec<Act> {
    let (mut before, after) = split(&call.arguments);
    let has = |options: &[&str]| {
        let mut names = before
            .iter()
            .map(|word| word.split('=').next().unwrap_or_default());
        names.any(|name| options.iter().any(|option| is(name, option)))
    };
    let point = |name: String, to: &str, switches| {
        vec![Act::Points {
            name,
            to: branch(to).to_owned(),
            switches,
        }]
    };
    match call.subcommand {
        "init" => {
            let given = Given::new(&before, "b", &["--initial-branch"]);
            let plain = |(name, _): &(&str, Option<&str>)| {
                ["q", "b"].contains(name) || is(name, "--quiet") || is(name, "--initial-branch")
            };
            let here = given.words.iter().all(|word| *word == ".");
            let starts = here && given.options.iter().all(plain);
            starts.then_some(Act::Starts).into_iter().collect()
        }
        "commit" => {
            let given = commit(&call.arguments);
            let amends = given.has("", "--amend");
            (!given.has("", "--dry-run"))
                .then_some(Act::Commits {
                    amends,
                    several: false,
                })
                .into_iter()
                .collect()
        }
        "cherry-pick" | "revert" | "am" => {
            if has(&["--abort", "--quit", "--skip"]) {
                vec![Act::Strays]
            } else {
                let names = ["--mainline", "--strategy", "--strategy-option"];
                let words = Given::new(&before, "mX", &names).words;
                let ranges =
                    call.subcommand == "am" || words.iter().any(|word| word.contains(".."));
                // A revert brings back what was there before the commit.
                let parent = if call.subcommand == "revert" { "^" } else { "" };
                let from = words.iter().filter(|_| !ranges);
                let brings = Act::Brings(from.map(|word| format!("{word}{parent}")).collect());
                let commits = !has(&["--no-commit"]) && !before.contains(&"-n");
                let commits = commits.then_some(Act::Commits {
                    amends: false,
                    several: ranges || words.len() != 1,
                });
                [brings].into_iter().chain(commits).collect()
            }
        }
        "merge" => {
            if has(&["--abort", "--quit"]) {
                return Vec::new();
            }
            let given = Given::new(
                &before,
                "msXF",
                &["--message", "--strategy", "--file", "--into-name"],
            );
            let names: Vec<_> = given
                .words
                .iter()
                .map(|name| branch(name).to_owned())
                .collect();
            let brings = Act::Brings(names.clone());
            if has(&["--squash"]) {
                return vec![brings];
            }
            // Without a commit, they are still held by nothing else.
            let commits = !has(&["--no-commit"]);
            let holds = if commits { names } else { Vec::new() };
            vec![
                brings,
                Act::Advances {
                    branch: None,
                    holds,
                },
            ]
        }
        "fetch" | "pull" => fetches(call, &before),
        "remote" => match before.first() {
            Some(&("remove" | "rm" | "prune")) => vec![Act::Forgets { tags: false }],
            // Alone, it only names the remote.
            Some(&"add") if call.fetches() == Fetched::Nothing => Vec::new(),
            // After these, the branches of the remote are others.
            Some(&("set-head" | "add" | "rename")) => vec![Act::Fetches(Vec::new())],
            Some(&"update") => {
                before.retain(|word| word.starts_with('-'));
                fetches(call, &before)
            }
            _ => Vec::new(),
        },
        "rebase" => match rebase(&call.arguments) {
            None if has(&["--continue", "--skip"]) => vec![Act::Resumes],
            None => vec![Act::Strays],
            Some(mut rebase) => {
                rebase.updates = rebase.updates.or(call.settings.then_some(true));
                let switch = rebase.branch.clone().map(|to| Act::Switches {
                    to,
                    detaches: false,
                });
                switch.into_iter().chain([Act::Rebases(rebase)]).collect()
            }
        },
        "reset" => match reset(&call.arguments) {
            Some((mode, to)) if !["HEAD", "@"].contains(&to) => {
                let to = branch(to).to_owned();
                let keeps = matches!(mode, None | Some("--soft" | "--mixed"));
                // Its files come into the folder with the next part that discards changes.
                let brings = keeps.then(|| Act::Brings(vec![to.clone()]));
                brings
                    .into_iter()
                    .chain([Act::Resets { to, keeps }])
                    .collect()
            }
            _ => Vec::new(),
        },
        "checkout" | "switch" => switches(
            call.subcommand,
            &before,
            after.is_some_and(|paths| !paths.is_empty()),
        ),
        "branch" => match branch_change(&call.arguments) {
            None if has(&["--set-upstream-to"])
                || before.iter().any(|word| word.starts_with("-u")) =>
            {
                vec![Act::Follows]
            }
            None => Vec::new(),
            Some((Change::Forgets, _)) => vec![Act::Forgets { tags: false }],
            Some((Change::Deletes(names), _)) => {
                vec![Act::Deletes(names.into_iter().map(str::to_owned).collect())]
            }
            Some((Change::Points(name, to), _)) => point(full(name), to, false),
            Some((Change::Renames { from, to, copies }, _)) => vec![Act::Renames {
                from: from.map(str::to_owned),
                to: to.to_owned(),
                copies,
            }],
        },
        "tag" => {
            // With any of these it lists tags.
            let asks = [
                "--points-at",
                "--contains",
                "--no-contains",
                "--merged",
                "--no-merged",
            ];
            let names = ["--message", "--file", "--local-user", "--sort", "--format"];
            let given = Given::new(&before, "mFu", &names);
            if given.has("d", "--delete") {
                return vec![Act::Forgets { tags: true }];
            }
            let lists = given.has("l", "--list")
                || given.has("n", "")
                || given.has("v", "--verify")
                || asks.iter().any(|option| given.has("", option));
            match given.words.as_slice() {
                [name, rest @ ..] if !lists => {
                    let to = rest.first().copied().unwrap_or("HEAD");
                    point(format!("refs/tags/{name}"), to, false)
                }
                _ => Vec::new(),
            }
        }
        "worktree" => {
            let given = Given::new(&before, "bB", &["--reason"]);
            let to = given.words.get(2).copied().unwrap_or("HEAD");
            match given.value("b", "").or(given.value("B", "")) {
                Some(name) => point(full(name), to, false),
                _ if given.words.first() == Some(&"move") => vec![Act::Moves],
                _ => Vec::new(),
            }
        }
        "push" => {
            let given = push_words(&before);
            let words = [given.words.as_slice(), &after.unwrap_or_default()].concat();
            let has = |option: &&str| given.has("", option);
            let from = |word: &&str| {
                word.trim_start_matches('+')
                    .split(':')
                    .next()
                    .map(branch)
                    .map(str::to_owned)
            };
            let mut names: Vec<String> = words.iter().skip(1).filter_map(from).collect();
            if ["--all", "--branches", "--mirror"].iter().any(has) {
                names = vec![EVERY.to_owned()];
            } else if names.is_empty() && !has(&"--tags") {
                names.push("HEAD".to_owned());
            }
            names.retain(|name| !name.is_empty());
            let deletes = given.has("d", "--delete");
            // One that deletes gives nothing, nor does one that pushes only what the submodules have.
            if deletes || given.value("", "--recurse-submodules") == Some("only") {
                names.clear();
            }
            let gone = words.iter().skip(1).copied().filter_map(|word| {
                let name = word.trim_start_matches('+');
                let name = name.strip_prefix(':').or(deletes.then_some(name))?;
                let name = name.strip_prefix("refs/heads/").unwrap_or(name);
                (!name.is_empty()).then(|| format!("refs/remotes/{}/{name}", words[0]))
            });
            let gone: Vec<_> = gone.collect();
            // The guard does not follow a push to this repository itself.
            if given.dry() || words.first() == Some(&".") {
                Vec::new()
            } else {
                let unpushes = (!gone.is_empty()).then_some(Act::Unpushes(gone));
                [Act::Pushes(names)].into_iter().chain(unpushes).collect()
            }
        }
        "stash" => {
            let given = stash(&call.arguments);
            let words = &given.words;
            let takes = |which: usize, drops| Act::Unstashes {
                which: Some(words.get(which).copied().unwrap_or("0").to_owned()),
                drops,
            };
            match words.first() {
                Some(&("list" | "show" | "create")) => Vec::new(),
                Some(&"apply") => vec![takes(1, false)],
                Some(&"pop") => vec![takes(1, true)],
                Some(&"drop") => vec![takes(1, true)],
                Some(&"branch") => vec![takes(2, true), Act::Strays],
                Some(&"clear") => vec![Act::Unstashes {
                    which: None,
                    drops: true,
                }],
                _ => vec![Act::Stashes {
                    ignored: given.has("a", "--all"),
                }],
            }
        }
        "bisect" => vec![Act::Strays],
        _ => Vec::new(),
    }
}

fn fetches(call: &Call, before: &[&str]) -> Vec<Act> {
    let given = Given::new(
        before,
        // The last two are of a pull.
        "josX",
        &[
            "--strategy",
            "--strategy-option",
            "--depth",
            "--deepen",
            "--shallow-since",
            "--shallow-exclude",
            "--jobs",
            "--upload-pack",
            "--refmap",
            "--server-option",
            "--negotiation-tip",
            "--filter",
        ],
    );
    let mut acts = Vec::new();
    let mut names = Vec::new();
    for word in given.words.iter().skip(1) {
        let (from, to) = word.split_once(':').unwrap_or((word, ""));
        names.push(from.trim_start_matches('+').to_owned());
        if word.contains(UNKNOWN) || from.contains('*') {
            names.clear();
            break;
        }
        // With force, it takes a branch back too.
        if (from.starts_with('+') || given.has("f", "--force")) && !to.is_empty() {
            acts.push(Act::Points {
                name: full(to),
                to: "\0".to_owned(),
                switches: false,
            });
        } else if !to.is_empty() {
            acts.push(Act::Advances {
                branch: Some(to.to_owned()),
                holds: Vec::new(),
            });
        }
    }
    let brings = match given.words.as_slice() {
        [] | [_] => vec!["@{upstream}".to_owned()],
        [remote, ..] => names
            .iter()
            .map(|name| format!("{remote}/{name}"))
            .collect(),
    };
    acts.push(Act::Fetches(names));
    // A setting may tell it to.
    if call.settings || call.arguments.contains(&"-p") || given.has("p", "--prune") {
        acts.push(Act::Forgets { tags: false });
    }
    if given.has("P", "--prune-tags") {
        acts.push(Act::Forgets { tags: true });
    }
    if call.subcommand == "pull" {
        // The last one counts.
        let says = given.options.iter().rev().find_map(|(name, value)| {
            if *name == "r" || is(name, "--rebase") {
                Some(!value.is_some_and(is_no))
            } else {
                is(name, "--no-rebase").then_some(false)
            }
        });
        // It then rebases nothing, whatever the settings say. Written in full, `--ff` is not short for it.
        let mut names = given.options.iter().map(|(name, _)| *name);
        let forward = names.any(|name| name != "--ff" && is(name, "--ff-only"));
        let forward = forward.then_some(false);
        let onto = brings.first().cloned();
        acts.push(Act::Brings(brings));
        acts.push(Act::Pulls {
            rebases: forward.or(says).or(call.settings.then_some(true)),
            updates: call.settings.then_some(true),
            onto: onto.unwrap_or_else(|| UNKNOWN.to_string()),
        });
    }
    acts
}

/// Where a `git checkout` or a `git switch` leaves `HEAD`.
fn switches(subcommand: &str, before: &[&str], paths: bool) -> Vec<Act> {
    let checkout_given;
    let switch_given;
    let (given, new, forced) = if subcommand == "checkout" {
        checkout_given = checkout(before);
        let given = &checkout_given;
        (given, given.value("b", ""), given.value("B", ""))
    } else {
        switch_given = switch(before);
        let given = &switch_given;
        (
            given,
            given.value("c", "--create"),
            given.value("C", "--force-create"),
        )
    };
    let first = given.words.first().map(|word| branch(word));
    let start = first.unwrap_or("HEAD");
    let point = |name: &str, to: &str| {
        vec![Act::Points {
            name: full(name),
            to: to.to_owned(),
            switches: true,
        }]
    };
    if let Some(name) = new.or(forced) {
        return point(name, start);
    }
    if let Some(name) = given.value("", "--orphan") {
        return point(name, "\0");
    }
    // With paths it stays where it is.
    if paths || given.words.len() > 1 || given.has("p", "--patch") {
        return Vec::new();
    }
    let detaches = given.has("d", "--detach");
    if let Some((_, name)) = first
        .filter(|_| given.has("t", "--track"))
        .and_then(|first| first.split_once('/'))
    {
        return point(name, start);
    }
    let to = first.or(detaches.then_some("HEAD"));
    to.map(|to| Act::Switches {
        to: to.to_owned(),
        detaches,
    })
    .into_iter()
    .collect()
}
