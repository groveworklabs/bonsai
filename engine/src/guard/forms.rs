//! The listed forms: what a call of git says, and which form it is.

use super::Fetched;
use crate::shell::{self, UNKNOWN, Word};

pub(super) const RESET: &str = "git reset --hard";
pub(super) const CLEAN: &str = "git clean";
pub(super) const CHECKOUT: &str = "git checkout -- <paths>";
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

pub(super) enum Destroys {
    /// Changes to tracked files in these paths, or in all when there are none. With a tree, what is staged is lost too,
    /// and untracked files that stand where the tree puts a file.
    Changes {
        tree: Option<String>,
        paths: Vec<String>,
        /// There was no `--`, so the first path is the tree when it names one.
        undecided: bool,
    },
    /// The files `git clean` removes when it is given these options and paths.
    Untracked {
        forced: bool,
        options: Vec<String>,
        paths: Vec<String>,
    },
}

pub(super) type Form = Option<(&'static str, Destroys)>;

/// The subcommand in the name of a program such as `git-reset`, which git keeps in a folder of its own.
pub(super) fn dashed(word: &Word) -> Option<&'static str> {
    let program = word.program();
    ["reset", "clean", "checkout"]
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
            elsewhere |= ["-C", "--git-dir", "--work-tree"].contains(&name);
            let takes_value = OTHERS[..8].contains(&name);
            if option == "-C" {
                let to = words.get(at).and_then(shell::literal);
                within = within.zip(to).map(|(mut within, to)| {
                    within.push(to.to_owned());
                    within
                });
            } else {
                settings = true;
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
        Some(Self {
            subcommand,
            unknown: unknown || aliased || strange,
            arguments: words.get(at..)?.iter().map(Word::argument).collect(),
            elsewhere,
            within,
            settings,
        })
    }

    /// The listed form this call is. It is `fed` when it gets more arguments than the text holds.
    pub(super) fn form(&self, fed: bool, unforced: bool) -> Form {
        let mut arguments = self.arguments.clone();
        if fed {
            arguments.push("\0");
        }
        match self.subcommand {
            "reset" => reset(&arguments),
            "clean" => clean(&arguments, self.settings || unforced),
            "checkout" => checkout(&arguments),
            _ => None,
        }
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

    /// Whether it is a `git config` that only reads. It is not when it is `fed` arguments, or when the shell may put
    /// others in the place of those it has: a second one is a value to write.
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

    /// Whether it is a `git checkout` that takes files git was told to skip too.
    pub(super) fn takes_skipped(&self) -> bool {
        let mut options = self.arguments.iter().take_while(|word| **word != "--");
        options.any(|word| is(word, "--ignore-skip-worktree-bits"))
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

pub(super) fn reset(arguments: &[&str]) -> Form {
    let mut hard = None;
    let mut maybe = false;
    let mut target = None;
    for word in arguments.iter().take_while(|word| **word != "--") {
        if is(word, "--hard") {
            hard = Some(true);
        } else if is(word, "--merge") {
            // It destroys what is staged, as `--hard` does.
            hard = Some(hard == Some(true));
        } else if is(word, "--patch") || *word == "-p" {
            // Git refuses it with `--hard`, unless `--no-patch` takes it back.
            hard = Some(hard == Some(true));
        } else if ["--soft", "--mixed", "--keep"]
            .iter()
            .any(|mode| is(word, mode))
        {
            hard = Some(false);
        } else if !word.starts_with('-') {
            // Text only the shell knows may be the option itself.
            maybe |= word.starts_with(UNKNOWN);
            target.get_or_insert(*word);
        }
    }
    hard.unwrap_or(maybe).then(|| {
        (
            RESET,
            Destroys::Changes {
                tree: Some(target.unwrap_or("HEAD").to_owned()),
                paths: Vec::new(),
                undecided: false,
            },
        )
    })
}

pub(super) fn clean(arguments: &[&str], unforced: bool) -> Form {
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
        } else if is(word, "--no-exclude") {
            options.retain(|option| !option.starts_with("--exclude="));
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
    (!dry).then(|| {
        (
            CLEAN,
            Destroys::Untracked {
                forced,
                options,
                paths: pathspecs(&paths),
            },
        )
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

pub(super) fn checkout(arguments: &[&str]) -> Form {
    let dashes = arguments.iter().position(|word| *word == "--");
    let (before, after) = arguments.split_at(dashes.unwrap_or(arguments.len()));
    let given = |letters: &[char], option: &str| {
        before.iter().any(|word| {
            is(word.split('=').next().unwrap_or_default(), option)
                || (word.starts_with('-') && !word.starts_with("--") && word.contains(letters))
        })
    };
    // These make a branch, and take no paths.
    if given(&['b', 'B'], "--orphan") {
        return None;
    }
    let mut words = before
        .iter()
        .filter(|word| !word.starts_with('-') || **word == "-")
        .map(|word| if *word == "-" { "@{-1}" } else { word });
    let mut paths: Vec<&str> = after.iter().skip(1).copied().collect();
    let mut tree = None;
    if dashes.is_some() {
        tree = words.next().map(str::to_owned);
    } else {
        paths.extend(words);
    }
    let undecided = dashes.is_none() && !paths.is_empty();
    // One asks its questions on standard input, the other reads the paths from there or from a file.
    if given(&['p'], "--patch") || given(&[], "--pathspec-from-file") {
        paths.push(":/");
    }
    (!paths.is_empty()).then(|| {
        (
            CHECKOUT,
            Destroys::Changes {
                tree,
                paths: paths.into_iter().map(str::to_owned).collect(),
                undecided,
            },
        )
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
