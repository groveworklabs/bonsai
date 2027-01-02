//! The listed forms: what a call of git says, and which form it is. Those that lose anything but files are in `commits`.

use super::{Fetched, MOVERS, commits};
use crate::shell::{self, UNKNOWN, Word};

pub(super) const CLEAN: &str = "git clean";
const RESET: &str = "git reset --hard";
const MERGE: &str = "git reset --merge";
const CHECKOUT: &str = "git checkout -- <paths>";
const RESTORE: &str = "git restore";

/// Options of git that change neither what a command reads nor what it destroys. The guard asks about any other.
const NEUTRAL: [&str; 7] = [
    "-p",
    "--paginate",
    "-P",
    "--no-pager",
    "--no-optional-locks",
    "--no-lazy-fetch",
    "--no-advice",
];
/// Options with which git prints something and runs no subcommand.
const PRINTS: [&str; 8] = [
    "-h",
    "--help",
    "-v",
    "--version",
    "--exec-path",
    "--html-path",
    "--man-path",
    "--info-path",
];
/// The other options of git. Those that may take the next word as their value come first.
const OTHERS: [&str; 15] = [
    "-C",
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--config-env",
    "--attr-source",
    "--shallow-file",
    "--exec-path",
    "--bare",
    "--no-replace-objects",
    "--literal-pathspecs",
    "--no-literal-pathspecs",
    "--glob-pathspecs",
    "--noglob-pathspecs",
];

/// A setting whose name starts like this changes what git prints, who it says made a commit, how one is signed or which
/// editor opens, and nothing else.
const COSMETIC: [&str; 9] = [
    "advice.",
    "color.",
    "commit.gpgsign",
    "core.editor",
    "core.pager",
    "gpg.",
    "pager.",
    "sequence.editor",
    "user.",
];

pub(super) enum Destroys {
    /// Changes to tracked files, and untracked files that stand where git puts one.
    Changes(Overwrite),
    /// The files `git clean` removes when it is given these options and paths.
    Untracked {
        forced: bool,
        options: Vec<String>,
        paths: Vec<String>,
    },
    /// The commits that only these branches hold, or only `HEAD` and its branch when there are none.
    Commits {
        branches: Vec<String>,
        /// Where they then stand, unless they are gone.
        to: Option<String>,
    },
    /// The last commit, which another one replaces.
    Amended,
    /// The commits that a rebase replaces.
    Rebased(Rebase),
    /// What the remote has.
    Pushed(Push),
    /// One stash, or all of them.
    Stashes(Option<String>),
    /// The folder of a worktree.
    Worktree { path: String, forced: bool },
    /// What these words say, whatever the repository holds.
    Always(&'static str),
}

#[derive(Debug)]
pub(super) struct Rebase {
    /// Without one, git takes the branch that the rebased one follows.
    pub(super) upstream: Option<String>,
    /// Where it puts the commits, when that is not the upstream.
    pub(super) onto: Option<String>,
    /// The branch it switches to first.
    pub(super) branch: Option<String>,
    /// It takes every commit of the branch.
    pub(super) root: bool,
    /// It leaves a branch alone that stands on its upstream already.
    pub(super) stays: bool,
    /// It takes the branches along that stand on the commits it replaces. With no answer here, a setting says so.
    pub(super) updates: Option<bool>,
    /// It puts the branch on the last commit that it shares with its upstream, and not on the upstream itself.
    pub(super) keeps: bool,
    /// It leaves out what its upstream once had. With no answer here, it does unless a setting says otherwise.
    pub(super) forks: Option<bool>,
}

/// A push that makes the remote drop what it has.
pub(super) struct Push {
    /// The words after the options: the remote and what goes where.
    pub(super) words: Vec<String>,
    pub(super) deletes: bool,
    /// Every branch goes, whether it is named or not.
    pub(super) all: bool,
    /// The remote refuses it when a branch is not where this clone last saw it.
    pub(super) leased: bool,
    /// The branches that a lease names, each with the commit that has to be there when it names that too.
    pub(super) leases: Vec<(String, Option<String>)>,
}

/// Files that git puts in the place of those in the folder.
#[derive(Clone)]
pub(super) struct Overwrite {
    /// The commit they come from. Without one they come from the index.
    pub(super) from: Option<String>,
    /// Where they go, or everywhere when there are none.
    pub(super) paths: Vec<String>,
    pub(super) loses: Loses,
    /// Git stops at an untracked file in the way, unless it ignores that file.
    pub(super) careful: bool,
    /// It switches to the branch that `from` names.
    pub(super) switches: bool,
    /// `git checkout` was given no `--`, so the first path is the commit when it names one, and alone a branch to
    /// switch to. Only then does `loses` hold.
    pub(super) undecided: bool,
}

/// Which changes to a tracked file are lost.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Loses {
    /// Git keeps them all, or stops.
    Nothing,
    /// What is not staged.
    Unstaged,
    /// What is staged and has not changed since. At a file that has, git stops.
    Staged,
    All,
}

pub(super) struct Form {
    pub(super) name: &'static str,
    pub(super) destroys: Destroys,
    /// Only text the guard cannot see says whether it is the form, or what it takes.
    pub(super) maybe: bool,
    /// It destroys something only in some states, so a subagent may run it in the others.
    pub(super) ordinary: bool,
}

/// The subcommand in the name of a program such as `git-reset`, which git keeps in a folder of its own.
pub(super) fn dashed(word: &Word) -> Option<&'static str> {
    let program = word.program();
    [
        "reset",
        "clean",
        "checkout",
        "restore",
        "switch",
        "branch",
        "commit",
        "filter-branch",
        "filter-repo",
        "gc",
        "prune",
        "push",
        "rebase",
        "reflog",
        "rm",
        "stash",
        "worktree",
    ]
    .into_iter()
    .find(|name| program.strip_prefix("git-") == Some(name))
}

/// What a call of git says.
pub(super) struct Call<'a> {
    pub(super) subcommand: &'a str,
    /// The subcommand is not in the text, so it may be any.
    pub(super) unknown: bool,
    pub(super) arguments: Vec<&'a str>,
    pub(super) elsewhere: bool,
    /// The folders it goes to, one after the other, when the text says which repository it runs in.
    pub(super) within: Option<Vec<String>>,
    /// It carries a setting, or an option that may change what the command does.
    pub(super) settings: bool,
}

impl<'a> Call<'a> {
    /// Reads the words of a call, from the program on. There is none without a subcommand.
    pub(super) fn new(words: &'a [Word]) -> Option<Self> {
        let (program, words) = words.split_first()?;
        let mut elsewhere = false;
        let mut within = Some(Vec::new());
        let mut settings = false;
        let mut aliased = false;
        let mut strange = false;
        let mut at = 0;
        let mut subcommand = dashed(program);
        let mut unknown = false;
        while subcommand.is_none() {
            let word = words.get(at)?;
            at += 1;
            let option = word.text.as_str();
            let (name, joined) = option.split_once('=').unzip();
            let name = name.unwrap_or(option);
            // What an option is set to may be unknown, but not which option it is.
            unknown = word.unknown()
                && (joined.is_none() || !option.starts_with('-') || name.contains([UNKNOWN, '{']));
            if unknown || !option.starts_with('-') {
                subcommand = Some(option);
                break;
            }
            if joined.is_none() && PRINTS.contains(&option) {
                return None;
            }
            if NEUTRAL.contains(&option) {
                continue;
            }
            // Git may know it, and the next word may be its value.
            strange |= !OTHERS.contains(&name) && name != "--icase-pathspecs";
            let takes_value = OTHERS[..8].contains(&name);
            if option == "-C" {
                let to = words.get(at).and_then(shell::literal);
                elsewhere |= to.is_none();
                within = within.zip(to).map(|(mut within, to)| {
                    within.push(to.to_owned());
                    within
                });
            } else {
                elsewhere |= ["--git-dir", "--work-tree"].contains(&name);
                let written = words.get(at).filter(|word| !word.unknown());
                settings |= option != "-c" || !written.is_some_and(|word| cosmetic(&word.text));
                // A setting does not change which commits there are.
                within = within.filter(|_| ["-c", "--config-env"].contains(&name));
            }
            let value = joined.or_else(|| words.get(at).map(|word| word.text.as_str()));
            if ["-c", "--config-env"].contains(&name) {
                aliased |= value.is_some_and(|value| {
                    let name = value.split('=').next().unwrap_or_default();
                    name.to_ascii_lowercase().starts_with("alias") || name.contains(UNKNOWN)
                });
            }
            at += usize::from(takes_value && joined.is_none());
        }
        let subcommand = subcommand?;
        let argument = |word: &'a Word| {
            if subcommand == "push" && word.names_current_branch() {
                "HEAD"
            } else {
                word.argument()
            }
        };
        Some(Self {
            subcommand,
            unknown: unknown || aliased || strange,
            arguments: words.get(at..)?.iter().map(argument).collect(),
            elsewhere,
            within,
            settings,
        })
    }

    /// The listed forms this call is: one for what it does to files, and one for anything else. It is `fed` when it gets
    /// more arguments than the text holds.
    pub(super) fn forms(&self, fed: bool, unforced: bool) -> Vec<Form> {
        let mut arguments = self.arguments.clone();
        // It prints how to use the subcommand.
        if matches!(arguments.first(), Some(&"-h" | &"--help")) {
            return Vec::new();
        }
        if fed {
            arguments.push("\0");
        }
        let changed = self.settings || unforced;
        let of_files = match self.subcommand {
            "reset" => reset(&arguments),
            "clean" => clean(&arguments, changed),
            "checkout" => checkout(&arguments),
            "restore" => restore(&arguments),
            "switch" => switch(&arguments),
            "rm" => remove(&arguments),
            _ => None,
        };
        let other = commits::form(self.subcommand, &arguments, changed);
        of_files.into_iter().chain(other).collect()
    }

    /// The forms this call is when only the shell knows the program. It is git when what follows can hardly be anything
    /// else.
    pub(super) fn hidden_forms(&self) -> Vec<Form> {
        let mut forms = self.forms(false, false);
        forms.retain(|form| match &form.destroys {
            Destroys::Untracked { forced, .. } => *forced,
            Destroys::Changes(overwrite) => match self.subcommand {
                "checkout" if !overwrite.undecided => true,
                "checkout" | "restore" => overwrite.paths.iter().any(|path| path.starts_with('.')),
                // Containers are removed like this too.
                "rm" => false,
                _ => overwrite.loses != Loses::Nothing,
            },
            // Other programs have a `prune` as well.
            _ => self.subcommand != "prune",
        });
        forms
    }

    /// Which names it may move because it fetches commits.
    pub(super) fn fetches(&self) -> Fetched {
        let any = |wanted: &dyn Fn(&str) -> bool| self.arguments.iter().any(|word| wanted(word));
        let short = |word: &str, letter: char| {
            word.starts_with('-') && !word.starts_with("--") && word.contains(letter)
        };
        let fetches = match self.subcommand {
            "fetch" | "pull" => true,
            "remote" => any(&|word| {
                ["update", "set-head"].contains(&word)
                    || is(word, "--fetch")
                    || short(word, 'f')
                    || word.contains(UNKNOWN)
            }),
            _ => false,
        };
        if !fetches {
            Fetched::Nothing
        } else if !any(&|word| word.contains([':', UNKNOWN])) {
            Fetched::Remote
        } else if any(&|word| is(word, "--update-head-ok") || short(word, 'u')) {
            Fetched::Head
        } else {
            // `<from>:<to>` names the branch it moves.
            Fetched::Local
        }
    }

    /// Whether it is a `git config` that only reads, or that sets what changes nothing here. It is not when it is `fed`
    /// arguments, or when the shell may put others in the place of those it has: a second one is a value to write.
    pub(super) fn reads_settings(&self, fed: bool) -> bool {
        const READS: [&str; 8] = [
            "--get",
            "--get-all",
            "--get-regexp",
            "--get-urlmatch",
            "--list",
            "-l",
            "get",
            "list",
        ];
        let scopes = ["--global", "--system", "--local", "--worktree"];
        let scoped = self
            .arguments
            .iter()
            .take_while(|word| scopes.contains(word));
        let rest = &self.arguments[scoped.count()..];
        self.subcommand == "config"
            && !fed
            && match rest {
                [first, ..] if READS.contains(first) => true,
                // Written or read, it changes nothing here.
                [name, ..] if cosmetic(name) => true,
                // Alone, the name of a setting prints it.
                [name] => {
                    let plain = |next: char| next.is_ascii_alphanumeric() || ".-_".contains(next);
                    name.contains('.') && !name.starts_with('-') && name.chars().all(plain)
                }
                _ => false,
            }
    }

    /// Whether it may tell git to go into submodules.
    pub(super) fn recurses(&self) -> bool {
        let mut options = self.arguments.iter().take_while(|word| **word != "--");
        options.any(|word| {
            let name = word.split('=').next().unwrap_or_default();
            is(name, "--recurse-submodules") || hides_word(word)
        })
    }

    /// Whether it is a `git checkout` or a `git restore` that takes files git was told to skip too.
    pub(super) fn takes_skipped(&self) -> bool {
        let mut options = self.arguments.iter().take_while(|word| **word != "--");
        ["checkout", "restore"].contains(&self.subcommand)
            && options.any(|word| is(word, "--ignore-skip-worktree-bits"))
    }

    /// Whether it is a `git add` that may stage files git ignores: with force, or with arguments that only the shell or
    /// another program knows and that may be it.
    pub(super) fn adds_ignored(&self, fed: bool, words: &[Word]) -> bool {
        let arguments = &words[words.len() - self.arguments.len()..];
        let mut options = arguments.iter().take_while(|word| word.text != "--");
        ["add", "stage"].contains(&self.subcommand)
            && (fed
                || options.any(|written| {
                    let word = written.argument();
                    let short =
                        word.starts_with('-') && !word.starts_with("--") && word.contains('f');
                    // A pattern may match a file that is named like the option.
                    short || is(word, "--force") || word.starts_with(UNKNOWN) || written.rewritten
                }))
    }

    /// Whether it may take a file out of the index and leave it in the folder, where `git clean` then takes it. This is
    /// for a call that is no form on files.
    pub(super) fn untracks(&self) -> bool {
        let given = Given::new(&split(&self.arguments).0, "", &[]);
        match self.subcommand {
            "clean" | "mv" => false,
            // Where a file with a change stands in the way, these stop, or keep it as a conflict or in a stash.
            subcommand if MOVERS.contains(&subcommand) => false,
            // It can take back a file that was added.
            "add" | "stage" => given.has("i", "--interactive"),
            "rm" => given.has("", "--cached") || given.words.iter().any(|word| hides_word(word)),
            "reset" => !given.has("", "--soft"),
            _ => true,
        }
    }

    /// Whether it is `git restore` without a source. With one, `--staged` can stage a path that git did not track.
    pub(super) fn restores_from_head(&self) -> bool {
        self.subcommand == "restore"
            && !self.arguments.iter().any(|word| {
                let long = word.split('=').next().unwrap_or_default();
                let short = word.starts_with('-') && !word.starts_with("--") && word.contains('s');
                short || is(long, "--source") || word.contains(UNKNOWN)
            })
    }
}

fn cosmetic(setting: &str) -> bool {
    let setting = setting.to_ascii_lowercase();
    COSMETIC.iter().any(|start| setting.starts_with(start))
}

fn reset(arguments: &[&str]) -> Option<Form> {
    let mut mode = None;
    let mut maybe = false;
    let mut target = None;
    for word in arguments.iter().take_while(|word| **word != "--") {
        let given = if is(word, "--hard") {
            Some(RESET)
        } else if is(word, "--merge") {
            Some(MERGE)
        } else if *word == "-p"
            || ["--patch", "--soft", "--mixed", "--keep"]
                .iter()
                .any(|mode| is(word, mode))
        {
            None
        } else {
            if !word.starts_with('-') {
                // Text only the shell knows may be the option itself.
                maybe |= word.starts_with(UNKNOWN);
                target.get_or_insert(*word);
            }
            continue;
        };
        // Git refuses `--patch` with either, unless `--no-patch` takes it back.
        let stays = mode.flatten().is_some() && (*word == "-p" || is(word, "--patch"));
        if !stays {
            mode = Some(given);
        }
    }
    let name = mode.unwrap_or(maybe.then_some(RESET))?;
    Some(Form {
        name,
        destroys: Destroys::Changes(Overwrite {
            from: Some(target.unwrap_or("HEAD").to_owned()),
            paths: Vec::new(),
            loses: if name == MERGE {
                Loses::Staged
            } else {
                Loses::All
            },
            careful: name == MERGE,
            switches: false,
            undecided: false,
        }),
        maybe: mode.is_none(),
        ordinary: false,
    })
}

fn clean(arguments: &[&str], unforced: bool) -> Option<Form> {
    let mut forced = unforced;
    let mut dry = false;
    let mut unread = false;
    let mut options: Vec<String> = Vec::new();
    let mut paths = Vec::new();
    let mut words = arguments.iter();
    while let Some(word) = words.next() {
        if *word == "--" {
            paths.extend(words.by_ref());
        } else if is(word, "--dry-run") {
            dry = true;
        } else if is(word, "--no-dry-run") {
            dry = false;
        } else if is(word, "--force") {
            forced = true;
            options.push("-f".to_owned());
        } else if is(word, "--interactive") {
            // It asks its questions on standard input, which another command may answer.
            forced = true;
        } else if let Some((option, pattern)) =
            word.split_once('=').filter(|_| word.starts_with("--"))
        {
            if is(option, "--exclude") {
                options.push(format!("--exclude={pattern}"));
            }
        } else if is(word, "--exclude") {
            options.extend(words.next().map(|pattern| format!("--exclude={pattern}")));
        } else if word.starts_with("--") {
        } else if word.starts_with(UNKNOWN) {
            // It may be options, and then the worst of them.
            forced = true;
            unread = true;
            options.extend(["-d", "-x"].map(str::to_owned));
            paths.push(word);
        } else if let Some(letters) = word.strip_prefix('-') {
            for (at, letter) in letters.char_indices() {
                match letter {
                    'n' => dry = true,
                    'e' => {
                        let pattern = &letters[at + 1..];
                        let pattern = if pattern.is_empty() {
                            words.next().copied()
                        } else {
                            Some(pattern)
                        };
                        options.extend(pattern.map(|pattern| format!("--exclude={pattern}")));
                        break;
                    }
                    'f' | 'd' | 'x' | 'X' => {
                        forced |= letter == 'f';
                        options.push(format!("-{letter}"));
                    }
                    'i' => forced = true,
                    _ => {}
                }
            }
        } else {
            paths.push(word);
        }
    }
    // It may also be a pattern such as `!name`, which takes back another. Without any, more is listed and not less.
    options.retain(|option| !unread || !option.starts_with("--exclude="));
    (!dry).then(|| Form {
        name: CLEAN,
        destroys: Destroys::Untracked {
            forced,
            options,
            paths: pathspecs(&paths),
        },
        maybe: arguments.iter().any(|word| hides(word)),
        ordinary: false,
    })
}

/// Whether a call of `git clean` has an exclusion that only the shell knows. It may take back another one, so there is
/// no safe way to list the files without it.
pub(super) fn hides_exclusion(words: &[Word]) -> bool {
    let short = |word: &str| word.starts_with('-') && !word.starts_with("--");
    words.iter().enumerate().any(|(at, word)| {
        let text = word.text.as_str();
        let before = at.checked_sub(1).map_or("", |at| words[at].text.as_str());
        let joined = is(text.split('=').next().unwrap_or_default(), "--exclude")
            || (short(text) && text.contains('e'));
        let follows = is(before, "--exclude") || (short(before) && before.ends_with('e'));
        word.unknown() && (joined || follows)
    })
}

/// What stands before any `--` in a call: the options, each a letter or a long name with the value it takes, and the
/// other words.
pub(super) struct Given<'a> {
    pub(super) options: Vec<(&'a str, Option<&'a str>)>,
    pub(super) words: Vec<&'a str>,
}

impl<'a> Given<'a> {
    /// Reads the words. The next word is the value of these letters and long names when nothing is joined to them.
    pub(super) fn new(words: &[&'a str], letters: &str, names: &[&str]) -> Self {
        let mut given = Self {
            options: Vec::new(),
            words: Vec::new(),
        };
        let mut rest = words.iter().copied();
        while let Some(word) = rest.next() {
            if word.starts_with("--") {
                let (name, joined) = word.split_once('=').unzip();
                let name = name.unwrap_or(word);
                // Written in full, `--force` is not short for `--force-create`.
                let takes = joined.is_none()
                    && name != "--force"
                    && names.iter().any(|option| is(name, option));
                let value = joined.or_else(|| takes.then(|| rest.next()).flatten());
                given.options.push((name, value));
            } else if let Some(cluster) =
                word.strip_prefix('-').filter(|cluster| !cluster.is_empty())
            {
                for (at, letter) in cluster.char_indices() {
                    let (before, joined) = cluster.split_at(at + letter.len_utf8());
                    let takes = letters.contains(letter);
                    let joined = Some(joined).filter(|joined| takes && !joined.is_empty());
                    let value = joined.or_else(|| takes.then(|| rest.next()).flatten());
                    given.options.push((&before[at..], value));
                    if takes {
                        break;
                    }
                }
            } else {
                given.words.push(word);
            }
        }
        given
    }

    /// Whether an option is given, by its letter or by its long name.
    pub(super) fn has(&self, letter: &str, long: &str) -> bool {
        self.find(letter, long).is_some()
    }

    /// The value of an option, the last one when it is given twice.
    pub(super) fn value(&self, letter: &str, long: &str) -> Option<&'a str> {
        self.find(letter, long)?
    }

    fn find(&self, letter: &str, long: &str) -> Option<Option<&'a str>> {
        let mut options = self.options.iter().rev();
        options
            .find(|(name, _)| *name == letter || is(name, long))
            .map(|(_, value)| *value)
    }

    /// Whether git only says what it would do.
    pub(super) fn dry(&self) -> bool {
        self.has("n", "--dry-run") && !self.has("", "--no-dry-run")
    }
}

/// The words before a `--` and those after it.
pub(super) fn split<'a>(arguments: &[&'a str]) -> (Vec<&'a str>, Option<Vec<&'a str>>) {
    let mut parts = arguments.splitn(2, |word| *word == "--").map(<[_]>::to_vec);
    (parts.next().unwrap_or_default(), parts.next())
}

fn checkout(arguments: &[&str]) -> Option<Form> {
    let (before, after) = split(arguments);
    let given = Given::new(
        &before,
        "bB",
        &["--orphan", "--conflict", "--pathspec-from-file"],
    );
    let forced = given.has("f", "--force");
    let mut words = given.words.iter().map(|word| branch(word));
    if given.has("b", "--orphan") || given.has("B", "--orphan") {
        return switch_to("git checkout", words.next_back(), forced, false);
    }
    let undecided = after.is_none() && !given.words.is_empty();
    let from = if undecided { None } else { words.next() };
    let mut paths: Vec<&str> = words.chain(after.unwrap_or_default()).collect();
    // One asks its questions on standard input, the other reads the paths from there or from a file.
    if given.has("p", "--patch") || given.has("", "--pathspec-from-file") {
        paths.push(":/");
    }
    if paths.is_empty() {
        return switch_to("git checkout", from, forced, false);
    }
    let loses = match from {
        _ if undecided && !forced => Loses::Nothing,
        None if !undecided => Loses::Unstaged,
        _ => Loses::All,
    };
    Some(Form {
        name: if undecided && forced {
            "git checkout -f"
        } else {
            CHECKOUT
        },
        maybe: paths.iter().any(|path| hides_word(path)),
        ordinary: false,
        destroys: Destroys::Changes(Overwrite {
            from: from.map(str::to_owned),
            paths: paths.into_iter().map(str::to_owned).collect(),
            loses,
            careful: false,
            switches: false,
            undecided,
        }),
    })
}

fn switch(arguments: &[&str]) -> Option<Form> {
    let (before, after) = split(arguments);
    let given = Given::new(
        &before,
        "cC",
        &["--create", "--force-create", "--orphan", "--conflict"],
    );
    let forced = given.has("f", "--force");
    let careful = !forced && given.has("", "--discard-changes");
    let words = [given.words.as_slice(), &after.unwrap_or_default()].concat();
    // Beside another word, one that only the shell knows may be the option.
    let maybe = !forced
        && !careful
        && words.len() > 1
        && words.iter().any(|word| word.starts_with(UNKNOWN));
    // With force this one takes every tracked file away. Any other form without a branch leaves the files alone.
    let orphan = (forced || careful) && given.has("", "--orphan");
    let branch = words.last().copied().or(orphan.then_some("HEAD"))?;
    let form = switch_to(
        "git switch",
        Some(branch),
        forced || careful || maybe,
        careful,
    )?;
    Some(Form { maybe, ..form })
}

/// A switch to a branch, or with force to where `HEAD` is already.
fn switch_to(command: &str, to: Option<&str>, forced: bool, careful: bool) -> Option<Form> {
    let to = to.or(forced.then_some("HEAD"))?;
    Some(Form {
        name: match (command, forced, careful) {
            ("git checkout", false, _) => "git checkout <branch>",
            ("git checkout", true, _) => "git checkout -f",
            (_, false, _) => "git switch",
            (_, true, false) => "git switch -f",
            (_, true, true) => "git switch --discard-changes",
        },
        destroys: Destroys::Changes(Overwrite {
            from: Some(branch(to).to_owned()),
            paths: Vec::new(),
            loses: if forced { Loses::All } else { Loses::Nothing },
            careful,
            switches: true,
            undecided: false,
        }),
        maybe: false,
        ordinary: false,
    })
}

/// The name of a branch as every command of git reads it.
pub(super) fn branch(word: &str) -> &str {
    if word == "-" { "@{-1}" } else { word }
}

fn restore(arguments: &[&str]) -> Option<Form> {
    let (before, after) = split(arguments);
    let given = Given::new(
        &before,
        "s",
        &["--source", "--conflict", "--pathspec-from-file"],
    );
    let mut paths = [given.words.as_slice(), &after.unwrap_or_default()].concat();
    if given.has("p", "--patch") || given.has("", "--pathspec-from-file") {
        paths.push(":/");
    }
    // Beside another word, one that only the shell knows may be any option.
    let hidden = paths.len() > 1 && given.words.iter().any(|word| word.starts_with(UNKNOWN));
    let staged = given.has("S", "--staged");
    // Without the folder it only unstages, as `git reset <paths>` does.
    if paths.is_empty() || (staged && !hidden && !given.has("W", "--worktree")) {
        return None;
    }
    let source = given
        .options
        .iter()
        .rfind(|(name, _)| *name == "s" || is(name, "--source"));
    let from = match source {
        _ if hidden => Some("\0"),
        Some((_, commit)) => *commit,
        None => staged.then_some("HEAD"),
    };
    Some(Form {
        name: RESTORE,
        maybe: paths.iter().any(|path| hides_word(path)),
        ordinary: false,
        destroys: Destroys::Changes(Overwrite {
            from: from.map(str::to_owned),
            paths: paths.into_iter().map(str::to_owned).collect(),
            loses: if staged || hidden {
                Loses::All
            } else {
                Loses::Unstaged
            },
            careful: false,
            switches: false,
            undecided: false,
        }),
    })
}

fn remove(arguments: &[&str]) -> Option<Form> {
    let (before, after) = split(arguments);
    let given = Given::new(&before, "", &["--pathspec-from-file"]);
    let mut paths = [given.words.as_slice(), &after.unwrap_or_default()].concat();
    if given.has("", "--pathspec-from-file") {
        paths.push(":/");
    }
    let takes = given.has("f", "--force") && !given.has("", "--cached") && !given.dry();
    (takes && !paths.is_empty()).then(|| Form {
        name: "git rm -f",
        maybe: paths.iter().any(|path| hides_word(path)),
        ordinary: true,
        destroys: Destroys::Changes(Overwrite {
            from: None,
            paths: paths.into_iter().map(str::to_owned).collect(),
            loses: Loses::All,
            careful: false,
            switches: false,
            undecided: false,
        }),
    })
}

/// Whether a word is a long option, which git lets one shorten.
pub(super) fn is(word: &str, option: &str) -> bool {
    word.len() > 2 && option.starts_with(word)
}

/// The paths as git takes them. When the shell would expand one that the guard cannot, they are the whole repository.
pub(super) fn pathspecs<Path: AsRef<str>>(paths: &[Path]) -> Vec<String> {
    let paths = paths.iter().map(AsRef::as_ref);
    if paths.clone().any(hides) {
        return vec![":/".to_owned()];
    }
    paths.map(str::to_owned).collect()
}

/// Whether the shell puts something else in the place of a path.
pub(super) fn hides(path: &str) -> bool {
    path.contains([UNKNOWN, '{', '}']) || path.starts_with('~')
}

/// The same for a word that may name a commit, such as `HEAD@{1}`.
pub(super) fn hides_word(word: &str) -> bool {
    hides(word) && (word.contains(UNKNOWN) || !word.contains("@{"))
}
