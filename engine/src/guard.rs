//! The guard: answers whether a shell command may run without the user being asked. The forms it knows, and the answer
//! to each, are in `engine/guard-list.md`; the two change together.

use std::collections::BTreeSet;
use std::io::{BufRead, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::shell::{self, MOST_STEPS, PREFIXES, PRINTERS, UNKNOWN, Word};

/// More than any system takes as one command, so what is over it is asked about unread.
const LARGEST_INPUT: u64 = 4 << 20;
/// A longer command is asked about unread, so that reading one takes a bounded time.
const LONGEST_COMMAND: usize = 64 << 10;
/// Enough to name what would be lost; the rest is only counted.
const LARGEST_LISTING: u64 = 1 << 20;
/// The index is read whole and hardly any of it is kept.
const LARGEST_INDEX: u64 = 64 << 20;
/// For reading the command and everything the guard asks git.
const GIT_TIME: Duration = Duration::from_millis(1500);
// The launcher stops the engine after two seconds, and the command would then run unasked. A test in `tests/pin.rs`
// holds the launcher to those two.
const _: () = assert!(GIT_TIME.as_millis() < 2000);
const NAMES_SHOWN: usize = 5;
const LONGEST_NAME: usize = 100;

const RESET: &str = "git reset --hard";
const CLEAN: &str = "git clean";
const CHECKOUT: &str = "git checkout -- <paths>";

/// Subcommands that leave no work at risk that was not at risk before.
/// `config` is one only when it reads: a setting may change what a later command does.
const HARMLESS: [&str; 16] = [
    "status",
    "log",
    "diff",
    "show",
    "branch",
    "remote",
    "rev-parse",
    "rev-list",
    "ls-files",
    "blame",
    "grep",
    "describe",
    "fetch",
    "push",
    "commit",
    "tag",
];

/// Subcommands that may move `HEAD` and change tracked files, and never stage a file git does not track: where one stands
/// in the way, they stop. `git restore` is one too, unless it has a source.
const MOVERS: [&str; 8] = [
    "checkout",
    "switch",
    "pull",
    "merge",
    "rebase",
    "cherry-pick",
    "revert",
    "stash",
];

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

const IN_SUBMODULE: &str = "it may reach into a submodule, which the guard does not read";
const IN_VARIABLE: &str = "part of the command is in a variable, a substitution or a pattern";

/// More words named `git` than this in one command are not tried one by one.
const MOST_GITS: usize = 8;

/// How the guard lists changes. Git compares the text of a file whose time alone changed, and writes no index content.
/// It tells which commit a submodule is at, and never looks inside one, where it would run what the submodule's own
/// settings name.
const STATUS: [&str; 6] = [
    "status",
    "--porcelain",
    "-z",
    "--untracked-files=no",
    "--no-renames",
    "--ignore-submodules=dirty",
];

/// Reads a hook's input and gives the hook's output, or nothing when the command may run unasked.
///
/// ```
/// let input = r#"{"tool_input": {"command": "git status"}, "cwd": "/"}"#;
/// assert_eq!(bonsai::guard(input.as_bytes()), None);
/// ```
pub fn guard(input: impl Read) -> Option<String> {
    let mut json = Vec::new();
    input.take(LARGEST_INPUT + 1).read_to_end(&mut json).ok()?;
    if json.len() as u64 > LARGEST_INPUT {
        return Some(output(
            "ask",
            "This command is too long for Bonsai's guard to read. Split it.",
        ));
    }
    let input: Value = serde_json::from_slice(&json).ok()?;
    let command = input["tool_input"]["command"].as_str()?;
    // Claude Code gives this field to a subagent's call, and to an in-process teammate's, and to no other.
    let subagent = !input["agent_id"].is_null();
    let folder = input["cwd"].as_str();

    let (decision, reason) = answer(command, folder, subagent)?;
    Some(output(decision, &reason))
}

fn output(decision: &str, reason: &str) -> String {
    json!({"hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": decision,
        "permissionDecisionReason": reason,
    }})
    .to_string()
}

fn answer(command: &str, folder: Option<&str>, subagent: bool) -> Option<(&'static str, String)> {
    let deadline = Instant::now() + GIT_TIME;
    let found = if command.len() > LONGEST_COMMAND {
        Err("is too long")
    } else {
        find(command).ok_or("nests too deep, or takes too long to follow")
    };
    let mut found = match found {
        Ok(found) => found,
        Err(why) => {
            let reason = format!("Bonsai's guard cannot read this command: it {why}. Split it.");
            return Some((if subagent { "deny" } else { "ask" }, reason));
        }
    };
    let repository = Repository {
        folder,
        within: &[],
        deadline,
    };
    found.retain(|listed| !repository.switches(listed));
    if subagent {
        let form = found.first()?.form;
        return Some((
            "deny",
            format!(
                "Bonsai's guard refuses `{form}` from a subagent, because it can destroy uncommitted work and only the \
                 user can agree to that. Do not get the same result another way. Report that it is needed, and leave \
                 it to the main agent."
            ),
        ));
    }
    let mut reasons: Vec<String> = Vec::new();
    for listed in &found {
        let form = listed.form;
        let work = listed
            .unclear
            .map_or_else(|| repository.at_risk(listed), Err);
        let unsure = |work: &Work, why| {
            let work = work.describe();
            format!("Bonsai's guard cannot tell whether this would destroy {work}: {why}.")
        };
        let mut say = |reason| {
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        };
        match work {
            Err(why) => say(format!(
                "Bonsai's guard cannot tell what `{form}` would destroy here: {why}."
            )),
            Ok((work, in_the_way)) => {
                if !work.is_empty() {
                    say(if listed.maybe {
                        unsure(&work, IN_VARIABLE)
                    } else {
                        format!("`{form}` would destroy {}.", work.describe())
                    });
                }
                if !in_the_way.is_empty() {
                    say(unsure(
                        &in_the_way,
                        "an earlier part of the command fetches commits",
                    ));
                }
            }
        }
    }
    (!reasons.is_empty()).then(|| ("ask", reasons.join(" ")))
}

/// A listed form that a command holds.
struct Listed {
    form: &'static str,
    destroys: Destroys,
    /// Why reading the repository would not tell what is lost.
    unclear: Option<&'static str>,
    /// Only text the guard cannot see says whether it is the form, or which files it takes.
    maybe: bool,
    /// It tells git to go into submodules, or holds a word before any `--` that only the shell knows and that may.
    recurses: bool,
    before: Before,
    /// The folders git is told to go to, one after the other, when the command says which repository it runs in.
    within: Option<Vec<String>>,
}

/// What the git commands before a form may have done.
#[derive(Clone, Copy, Default)]
struct Before {
    /// Changed the index or the tracked files.
    changed: bool,
    /// Staged files that git did not track.
    staged: bool,
    /// Staged files that git ignores.
    ignored: bool,
    /// Moved `HEAD`, so a commit named after it is another one by now.
    moved: bool,
    fetched: Fetched,
}

/// Which names the fetches before a form may have moved. Each one moves those above it too.
#[derive(Clone, Copy, Default, PartialEq, PartialOrd)]
enum Fetched {
    #[default]
    Nothing,
    /// Every name but `HEAD` and those of local branches.
    Remote,
    /// Local branches too.
    Local,
    /// `HEAD` too, without the files.
    Head,
}

enum Destroys {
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

type Form = Option<(&'static str, Destroys)>;

/// Every listed form in a command, or nothing when the command is too hard to follow.
fn find(command: &str) -> Option<Vec<Listed>> {
    let reading = shell::read(command)?;
    let mut found = Vec::new();
    let mut before = Before::default();
    let mut configured = false;
    let mut unstashed = false;
    let mut steps = 0;
    if let Some(doubt) = reading.doubt {
        found.push(unnamed(doubt));
    }
    for command in reading.commands {
        let words = &command.words;
        let first = words[0].program();
        if PRINTERS.contains(&first.as_str()) {
            continue;
        }
        // A setting may let `git clean` run without force, or change which files a command takes.
        let unforced = command.settings || configured;
        // `xargs` adds arguments that only it knows.
        let feeder = words.iter().position(|word| word.program() == "xargs");
        let fed = |at: usize| feeder.is_some_and(|feeder| feeder < at);
        let mut gits = (0..words.len())
            .filter(|at| words[*at].program() == "git" || dashed(&words[*at]).is_some());
        let mut git = gits.next();
        // Behind another program, any such word may be the one that runs.
        if git.is_some_and(|at| at > 0) {
            let listed = |at: &usize| {
                Call::new(&words[*at..])
                    .is_some_and(|call| call.unknown || call.form(fed(*at), unforced).is_some())
            };
            let tried: Vec<usize> = git
                .into_iter()
                .chain(gits.by_ref().take(MOST_GITS))
                .collect();
            git = tried.iter().copied().find(listed).or(git);
            if gits.next().is_some() {
                found.push(unnamed("it names git too often"));
            }
        }
        let (at, call, form) = if let Some(at) = git {
            let Some(call) = Call::new(&words[at..]) else {
                if fed(at) {
                    found.push(unnamed("another program gives it its arguments"));
                }
                continue;
            };
            let form = call.form(fed(at), unforced);
            if call.unknown {
                found.push(unnamed(
                    "its subcommand is in a variable, a substitution, a pattern or a setting, or after an option the guard does not \
                     know",
                ));
                continue;
            }
            if form.is_none() {
                unstashed |= call.subcommand == "stash"
                    && call.arguments.iter().any(|word| {
                        ["pop", "apply", "branch"].contains(word) || word.contains(UNKNOWN)
                    });
                let reads = call.reads_settings(at > 0);
                configured |= call.subcommand == "config" && !reads;
                let fetched = call.fetches();
                if fetched > before.fetched {
                    before.fetched = fetched;
                }
                if !reads && !HARMLESS.contains(&call.subcommand) {
                    let moves = MOVERS.contains(&call.subcommand);
                    before.changed = true;
                    before.moved |= moves;
                    before.staged |= !moves && !call.restores_from_head();
                    before.ignored |= call.adds_ignored(at > 0, &words[at..]);
                }
            }
            (at, call, form)
        } else {
            // A program that only the shell knows is git when what follows can hardly be anything else.
            let places = if PREFIXES.contains(&first.as_str()) {
                words.len()
            } else {
                1
            };
            let mut unknown = (0..places).filter(|at| words[*at].unknown());
            // Each one is read up to the end of the command.
            steps += unknown.clone().map(|at| words.len() - at).sum::<usize>();
            if steps > MOST_STEPS {
                return None;
            }
            let hidden = unknown.find_map(|at| {
                let call = Call::new(&words[at..])?;
                let form = match call.subcommand {
                    "reset" => reset(&call.arguments),
                    "clean" => clean(&call.arguments, false).filter(|(_, destroys)| {
                        matches!(destroys, Destroys::Untracked { forced: true, .. })
                    }),
                    "checkout" => checkout(&call.arguments).filter(|(_, destroys)| {
                        !matches!(destroys, Destroys::Changes { undecided: true, paths, .. }
                            if !paths.iter().any(|path| path.starts_with('.')))
                    }),
                    _ => None,
                };
                form.map(|form| (at, call, Some(form)))
            });
            let Some(hidden) = hidden else {
                continue;
            };
            hidden
        };
        let Some((form, destroys)) = form else {
            continue;
        };
        let from_variable = words[at].unknown()
            || words[at..].iter().any(|word| {
                word.variable
                    && (word.text.starts_with('-')
                        || word.program() == "git"
                        || word.text == call.subcommand)
            });
        let within = call.within.clone().filter(|_| !command.elsewhere);
        // It may turn out to switch to a branch.
        let switches = matches!(
            destroys,
            Destroys::Changes {
                undecided: true,
                ..
            }
        );
        let unclear = if command.nested {
            Some("it is in a substitution, or in text that another shell runs")
        } else if from_variable || (form == CLEAN && hides_exclusion(&words[at..])) {
            Some(IN_VARIABLE)
        } else if at > 0 {
            Some("another program runs it")
        } else if command.elsewhere || call.elsewhere || (switches && within.is_none()) {
            Some("the command changes the folder or names another repository first")
        } else if command.settings || call.settings || configured {
            Some("it carries a setting or an option that may change what git does")
        } else if form == CHECKOUT && call.takes_skipped() {
            Some(
                "it takes files that git was told to skip, and git does not list a change to those",
            )
        } else if unstashed {
            Some("the command takes work out of the stash first")
        } else {
            None
        };
        let maybe = match &destroys {
            _ if form == RESET => !call.arguments.iter().any(|word| is(word, "--hard")),
            Destroys::Changes { paths, .. } => paths.iter().any(|path| hides_word(path)),
            Destroys::Untracked { .. } => call.arguments.iter().any(|word| hides(word)),
        };
        found.push(Listed {
            form,
            destroys,
            unclear,
            maybe,
            recurses: call.recurses(),
            before,
            within,
        });
        before.changed |= switches;
        before.moved |= switches;
    }
    Some(found)
}

/// Stands for a form that the guard cannot name.
fn unnamed(why: &'static str) -> Listed {
    Listed {
        form: "git",
        destroys: Destroys::Changes {
            tree: None,
            paths: Vec::new(),
            undecided: false,
        },
        unclear: Some(why),
        maybe: false,
        recurses: false,
        before: Before::default(),
        within: None,
    }
}

/// The subcommand in the name of a program such as `git-reset`, which git keeps in a folder of its own.
fn dashed(word: &Word) -> Option<&'static str> {
    let program = word.program();
    ["reset", "clean", "checkout"]
        .into_iter()
        .find(|name| program.strip_prefix("git-") == Some(name))
}

/// What a call of git says.
struct Call<'a> {
    subcommand: &'a str,
    /// The subcommand is not in the text, so it may be any.
    unknown: bool,
    arguments: Vec<&'a str>,
    elsewhere: bool,
    /// The folders it goes to, one after the other, when the text says which repository it runs in.
    within: Option<Vec<String>>,
    /// It carries a setting, or an option that may change what the command does.
    settings: bool,
}

impl<'a> Call<'a> {
    /// Reads the words of a call, from the program on. There is none without a subcommand.
    fn new(words: &'a [Word]) -> Option<Self> {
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
    fn form(&self, fed: bool, unforced: bool) -> Form {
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
    fn fetches(&self) -> Fetched {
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
    fn reads_settings(&self, fed: bool) -> bool {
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
    fn recurses(&self) -> bool {
        let mut options = self.arguments.iter().take_while(|word| **word != "--");
        options.any(|word| {
            let name = word.split('=').next().unwrap_or_default();
            is(name, "--recurse-submodules") || hides_word(word)
        })
    }

    /// Whether it is a `git checkout` that takes files git was told to skip too.
    fn takes_skipped(&self) -> bool {
        let mut options = self.arguments.iter().take_while(|word| **word != "--");
        options.any(|word| is(word, "--ignore-skip-worktree-bits"))
    }

    /// Whether it is a `git add` that may stage files git ignores: with force, or with arguments that only the shell or
    /// another program knows and that may be it.
    fn adds_ignored(&self, fed: bool, words: &[Word]) -> bool {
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
    fn restores_from_head(&self) -> bool {
        self.subcommand == "restore"
            && !self.arguments.iter().any(|word| {
                let long = word.split('=').next().unwrap_or_default();
                let short = word.starts_with('-') && !word.starts_with("--") && word.contains('s');
                short || is(long, "--source") || word.contains(UNKNOWN)
            })
    }
}

fn reset(arguments: &[&str]) -> Form {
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

fn clean(arguments: &[&str], unforced: bool) -> Form {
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
fn hides_exclusion(words: &[Word]) -> bool {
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

fn checkout(arguments: &[&str]) -> Form {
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
fn is(word: &str, option: &str) -> bool {
    word.len() > 2 && option.starts_with(word)
}

/// The paths as git takes them. When the shell would expand one that the guard cannot, they are the whole repository.
fn pathspecs<Path: AsRef<str>>(paths: &[Path]) -> Vec<String> {
    let paths = paths.iter().map(AsRef::as_ref);
    if paths.clone().any(hides) {
        return vec![":/".to_owned()];
    }
    paths.map(str::to_owned).collect()
}

/// Whether the shell puts something else in the place of a path.
fn hides(path: &str) -> bool {
    path.contains([UNKNOWN, '{', '}']) || path.starts_with('~')
}

/// The same for a word that may name a commit, such as `HEAD@{1}`.
fn hides_word(word: &str) -> bool {
    hides(word) && (word.contains(UNKNOWN) || !word.contains("@{"))
}

#[derive(Default)]
struct Work {
    changed: BTreeSet<String>,
    untracked: BTreeSet<String>,
}

impl Work {
    fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.untracked.is_empty()
    }

    fn describe(&self) -> String {
        let mut kinds = Vec::new();
        for (kind, names) in [
            ("uncommitted changes to", &self.changed),
            ("files git does not track:", &self.untracked),
        ] {
            if names.is_empty() {
                continue;
            }
            let shown: Vec<String> = names
                .iter()
                .take(NAMES_SHOWN)
                .map(|name| quoted(name))
                .collect();
            let more = match names.len() - shown.len() {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            kinds.push(format!("{kind} {}{more}", shown.join(", ")));
        }
        kinds.join(", and ")
    }
}

/// A file's name in quotes, so that it reads as data. Every character that does not show is escaped.
fn quoted(name: &str) -> String {
    let mut short: String = name.chars().take(LONGEST_NAME).collect();
    if short.len() < name.len() {
        short.push('…');
    }
    format!("{short:?}")
}

struct Repository<'a> {
    folder: Option<&'a str>,
    /// The folders git goes to from there, resolved by git as it does for the command.
    within: &'a [String],
    deadline: Instant,
}

/// Why git gave no answer. The guard then asks, and gives the reason.
type Failure = &'static str;
const FAILED: Failure = "git cannot read this repository";
const SLOW: Failure = "git did not answer in time";

impl Repository<'_> {
    /// What a listed form would destroy, and what it may if a commit that is not here yet has a file in its place.
    fn at_risk(&self, listed: &Listed) -> Result<(Work, Work), Failure> {
        let top = self.top()?;
        let mut work = Work::default();
        let mut in_its_way = Work::default();
        let within = match &listed.destroys {
            Destroys::Changes {
                tree,
                paths,
                undecided,
            } => {
                let fetched = listed.before.fetched;
                let (tree, paths) = if *undecided {
                    self.decide(paths, fetched)?
                } else {
                    (tree.clone(), pathspecs(paths))
                };
                if *undecided && paths.is_empty() {
                    let replaces = tree.map(|tree| self.replaces_submodule(&tree, &paths));
                    if replaces.transpose()?.unwrap_or_default() {
                        return Err(IN_SUBMODULE);
                    }
                    return Ok((work, in_its_way));
                }
                self.names_no_filter()?;
                let before = &listed.before;
                let ignored = before.ignored;
                let relative = |tree: &str| tree.contains(['@', '~', '^']) || tree.contains("HEAD");
                let named = tree.as_deref().filter(|tree| *tree != "HEAD");
                let relocated = before.moved && named.is_some_and(relative);
                let unknown = tree.as_deref().is_some_and(|tree| tree.contains(UNKNOWN));
                let fetches = match tree.as_deref() {
                    Some(tree) if !unknown => self.may_move(tree, fetched)?,
                    _ => false,
                };
                // What was staged may have put something else in a submodule's place.
                let reaches = listed.recurses || unknown || fetches || relocated || before.staged;
                if (reaches || self.recurses()?) && !self.submodules(&paths)?.is_empty() {
                    return Err(IN_SUBMODULE);
                }
                match tree.as_deref() {
                    None => work.changed = self.changed(&paths, true)?,
                    Some(_) if fetches => {
                        work.changed = self.uncommitted(&paths)?;
                        in_its_way.untracked = self.untracked(&paths, ignored)?;
                    }
                    Some("HEAD") => work.changed = self.uncommitted(&paths)?,
                    Some(_) if unknown => {
                        work.changed = self.uncommitted(&paths)?;
                        work.untracked = self.untracked(&paths, ignored)?;
                    }
                    Some(tree) => {
                        if !self.is_tree(tree)? {
                            return Err("the commit or branch it names is not in this repository");
                        }
                        if self.replaces_submodule(tree, &paths)? {
                            return Err(IN_SUBMODULE);
                        }
                        work.changed = self.uncommitted(&paths)?;
                        let added = [
                            "diff",
                            "--no-relative",
                            "--ignore-submodules=dirty",
                            "--name-only",
                            "-z",
                            "--no-renames",
                            "--diff-filter=A",
                            "HEAD",
                        ];
                        work.untracked = self.names(&added, Some(tree), &paths)?;
                        work.untracked.retain(|name| in_the_way(&top.join(name)));
                    }
                }
                if before.staged || relocated {
                    in_its_way = Work::default();
                    work.untracked.extend(self.untracked(&paths, ignored)?);
                }
                paths
            }
            Destroys::Untracked {
                forced,
                options,
                paths,
            } => {
                let setting = [
                    "config",
                    "--type=bool",
                    "--default=true",
                    "clean.requireForce",
                ];
                if !forced && self.git(&setting)? != "false\n" {
                    return Ok((work, in_its_way));
                }
                self.names_no_filter()?;
                // With force given twice, it removes a submodule that an earlier part took out of the index.
                let twice = options.iter().filter(|option| *option == "-f").count() > 1;
                if listed.before.changed
                    && (twice || listed.recurses)
                    && !self.submodules(&[])?.is_empty()
                {
                    return Err(IN_SUBMODULE);
                }
                // The dry run comes first and nothing in `options` undoes it: `clean` builds them, one by one.
                let mut dry_run = vec!["clean", "--dry-run"];
                dry_run.extend(options.iter().map(String::as_str));
                dry_run.push("--");
                dry_run.extend(paths.iter().map(String::as_str));
                work.untracked = self
                    .git(&dry_run)?
                    .lines()
                    .filter_map(|line| line.strip_prefix("Would remove "))
                    .map(str::to_owned)
                    .collect();
                paths.clone()
            }
        };
        if listed.before.changed {
            work.changed.extend(self.uncommitted(&within)?);
        }
        Ok((work, in_its_way))
    }

    /// Fails when the repository's own settings define a filter: a program that git runs when it compares the files.
    /// One in the user's settings is the user's own, such as the filter of git-lfs. Reading settings runs nothing.
    fn names_no_filter(&self) -> Result<(), Failure> {
        let listing = ["config", "--list", "--show-scope", "--name-only", "-z"];
        let settings = self.git(&listing)?;
        let mut parts = settings.split_terminator('\0');
        while let (Some(scope), Some(name)) = (parts.next(), parts.next()) {
            if ["local", "worktree"].contains(&scope) && name.starts_with("filter.") {
                return Err(
                    "the repository's own settings define a filter, a program that reading the files would run",
                );
            }
        }
        Ok(())
    }

    /// The folder of the work tree. Fails outside one, where `git diff` would compare two folders.
    fn top(&self) -> Result<PathBuf, Failure> {
        let top = self
            .git(&["rev-parse", "--show-toplevel"])
            .map_err(|why| instead(why, "it cannot read a git repository in this folder"))?;
        Ok(PathBuf::from(top.trim_end_matches('\n')))
    }

    /// Whether a setting tells git to go into submodules.
    fn recurses(&self) -> Result<bool, Failure> {
        let setting = [
            "config",
            "--type=bool",
            "--default=false",
            "submodule.recurse",
        ];
        Ok(self.git(&setting)? == "true\n")
    }

    /// The submodules in these paths, or all when there are none. One with no files in it is not checked out, and has
    /// nothing to lose.
    fn submodules(&self, paths: &[String]) -> Result<Vec<String>, Failure> {
        let everything = [":/".to_owned()];
        let paths = if paths.is_empty() { &everything } else { paths };
        let mut arguments = vec!["ls-files", "--stage", "--full-name", "-z", "--"];
        arguments.extend(paths.iter().map(String::as_str));
        let entries = self.read(&arguments, |stdout| {
            let mut index = std::io::BufReader::new(stdout.take(LARGEST_INDEX));
            let mut kept = Vec::new();
            let mut entry = Vec::new();
            let mut length = 0;
            while index.read_until(b'\0', &mut entry)? > 0 {
                length += entry.len() as u64;
                if entry.starts_with(b"160000 ") {
                    kept.extend_from_slice(&entry);
                }
                entry.clear();
            }
            Ok((length < LARGEST_INDEX).then_some(kept))
        })?;
        if entries.is_empty() {
            return Ok(Vec::new());
        }
        let top = self.top()?;
        let holds_files = |name: &&str| match top.join(name).read_dir() {
            Ok(mut files) => files.next().is_some(),
            Err(error) => in_place(&error),
        };
        let names = entries
            .split_terminator('\0')
            .filter_map(|entry| Some(entry.split_once('\t')?.1));
        Ok(names.filter(holds_files).map(str::to_owned).collect())
    }

    /// Whether a tree has a file where a submodule stands, or in place of a folder above it. Git then removes the
    /// submodule's files. Those the tree has inside its folder are found as any others in the way. The submodules are
    /// those of the index, which may hold one that `HEAD` does not have yet.
    fn replaces_submodule(&self, tree: &str, paths: &[String]) -> Result<bool, Failure> {
        let submodules = self.submodules(paths)?;
        if submodules.is_empty() {
            return Ok(false);
        }
        // The names are git's own, and one may look like a pattern.
        let mut arguments = vec![
            "--literal-pathspecs",
            "ls-tree",
            "--full-tree",
            "-z",
            "--end-of-options",
            tree,
            "--",
        ];
        for name in &submodules {
            arguments.extend(name.match_indices('/').map(|(end, _)| &name[..end]));
            arguments.push(name);
        }
        let entries = self.git(&arguments)?;
        let mut entries = entries.split_terminator('\0');
        Ok(entries.any(|entry| entry.split(' ').nth(1) == Some("blob")))
    }

    /// Whether `git checkout` with one word and no `--` only switches to a branch, which destroys nothing unless the
    /// branch has something else in a submodule's place. That is for the repository to say in which it runs, so with a
    /// folder the command does not name, the word may be a file.
    fn switches(&self, listed: &Listed) -> bool {
        let Destroys::Changes {
            paths,
            undecided: true,
            ..
        } = &listed.destroys
        else {
            return false;
        };
        let [word] = paths.as_slice() else {
            return false;
        };
        if hides_word(word) || word.starts_with(':') {
            return false;
        }
        let Some(within) = &listed.within else {
            return false;
        };
        let there = Repository { within, ..*self };
        match there.is_tree(word) {
            Ok(true) => there.replaces_submodule(word, &[]) == Ok(false),
            // A name git knows neither as a commit nor as a file may be a branch of a remote.
            Ok(false) => listed.unclear.is_none() && self.is_tracked(word) == Ok(false),
            Err(_) => false,
        }
    }

    /// Tells the tree from the paths where no `--` does, as git does. With no paths, it switches to a branch.
    fn decide(
        &self,
        words: &[String],
        fetched: Fetched,
    ) -> Result<(Option<String>, Vec<String>), Failure> {
        let (first, rest) = words.split_first().ok_or(FAILED)?;
        if hides_word(first) {
            // It may be a path, or a tree and paths. When it is the only word it is often a branch, which keeps
            // untracked files.
            let tree = if rest.is_empty() { "HEAD" } else { "\0" };
            return Ok((Some(tree.to_owned()), vec![":/".to_owned()]));
        }
        // The commit two branches share, which `rev-parse` cannot verify.
        if first.contains("...") {
            return Ok((Some("\0".to_owned()), pathspecs(rest)));
        }
        if !first.starts_with(':') && self.is_tree(first)? {
            return Ok((Some(first.clone()), pathspecs(rest)));
        }
        // A name that is neither may come with the fetch.
        if fetched > Fetched::Nothing && !rest.is_empty() && !self.is_tracked(first)? {
            return Ok((Some(first.clone()), pathspecs(rest)));
        }
        Ok((None, pathspecs(words)))
    }

    fn is_tracked(&self, path: &str) -> Result<bool, Failure> {
        let files = self.names(&["ls-files", "-z"], None, &[path.to_owned()])?;
        Ok(!files.is_empty())
    }

    /// Whether a fetch may have made a name mean another commit than it does now.
    fn may_move(&self, name: &str, fetched: Fetched) -> Result<bool, Failure> {
        let base = name.split(['~', '^']).next().unwrap_or_default();
        Ok(match fetched {
            Fetched::Nothing => false,
            Fetched::Head => true,
            _ if ["HEAD", "@"].contains(&base) => false,
            Fetched::Local => true,
            Fetched::Remote => !self.is_tree(&format!("refs/heads/{base}"))?,
        })
    }

    fn is_tree(&self, name: &str) -> Result<bool, Failure> {
        let tree = format!("{name}^{{tree}}");
        match self.git(&[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &tree,
        ]) {
            Ok(_) => Ok(true),
            Err(FAILED) => Ok(false),
            Err(why) => Err(why),
        }
    }

    /// The files whose text in the work tree or in the index is in no commit.
    fn uncommitted(&self, paths: &[String]) -> Result<BTreeSet<String>, Failure> {
        self.changed(paths, false)
    }

    /// The tracked files that differ from the index in the work tree, and those the index has changed unless they are
    /// left out.
    fn changed(&self, paths: &[String], unstaged_only: bool) -> Result<BTreeSet<String>, Failure> {
        let entries = self.names(&STATUS, None, paths)?;
        // Each starts with a letter for the index, a letter for the work tree and a space.
        let entries = entries
            .iter()
            .filter(|entry| !unstaged_only || entry.as_bytes().get(1) != Some(&b' '));
        Ok(entries
            .filter_map(|entry| entry.get(3..))
            .map(str::to_owned)
            .collect())
    }

    /// The files git does not track, with those it ignores only when the command may have staged them.
    fn untracked(&self, paths: &[String], ignored: bool) -> Result<BTreeSet<String>, Failure> {
        let mut listing = vec!["ls-files", "--others", "-z"];
        listing.extend((!ignored).then_some("--exclude-standard"));
        if paths.is_empty() {
            return self.names(&listing, None, &[":/".to_owned()]);
        }
        self.names(&listing, None, paths)
    }

    /// The names a git command lists for a revision and paths.
    fn names(
        &self,
        command: &[&str],
        revision: Option<&str>,
        paths: &[String],
    ) -> Result<BTreeSet<String>, Failure> {
        let mut arguments = command.to_vec();
        // A revision that starts with a dash would be read as an option.
        arguments.extend(revision.is_some().then_some("--end-of-options"));
        arguments.extend(revision);
        arguments.push("--");
        arguments.extend(paths.iter().map(String::as_str));
        let listing = self.git(&arguments)?;
        Ok(listing.split_terminator('\0').map(str::to_owned).collect())
    }

    /// What a git command prints. A listing longer than the guard reads is a failure, because what is cut off may matter.
    fn git(&self, arguments: &[&str]) -> Result<String, Failure> {
        self.read(arguments, |stdout| {
            let mut listing = Vec::new();
            stdout.take(LARGEST_LISTING).read_to_end(&mut listing)?;
            Ok(((listing.len() as u64) < LARGEST_LISTING).then_some(listing))
        })
    }

    /// Runs git, and gives what `listing` keeps of its output, which is nothing when there is more than it reads.
    fn read(
        &self,
        arguments: &[&str],
        listing: fn(ChildStdout) -> std::io::Result<Option<Vec<u8>>>,
    ) -> Result<String, Failure> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(SLOW);
        }
        let mut child = Command::new("git")
            // The repository's own monitor is a program that would run, and one that git may leave running.
            .args(["-c", "core.fsmonitor=false", "-c", "core.quotePath=false"])
            // Nor any of its hooks. No test can hold this, because nothing the guard reads starts one now.
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(self.within.iter().flat_map(|folder| ["-C", folder]))
            .args(arguments)
            .current_dir(self.folder.ok_or("Claude Code did not name the folder")?)
            // Read in one language, write no index content, fetch nothing.
            .env("LC_ALL", "C")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            // A group of its own, so that what git starts can be stopped with it.
            .process_group(0)
            .spawn()
            .map_err(|_| "it cannot run git in this folder")?;
        let group = child.id().to_string();
        let stdout = child.stdout.take().ok_or(FAILED)?;
        let (sender, receiver) = mpsc::channel();
        // Git may end its output and stay, so the wait for it has the same deadline.
        std::thread::spawn(move || {
            let listing = listing(stdout);
            let status = child.wait();
            let _ = sender.send(listing.and_then(|listing| Ok((listing, status?))));
        });
        let Ok(Ok((listing, status))) = receiver.recv_timeout(left) else {
            // The standard library stops one process, and a shell's own `kill` a group.
            let _ = Command::new("/bin/sh")
                .args(["-c", "kill -s KILL -- \"-$0\""])
                .arg(group)
                .stderr(Stdio::null())
                .status();
            return Err(SLOW);
        };
        match listing {
            None => Err("git lists more here than the guard reads"),
            // With another character in its place, the name would be that of another file.
            Some(listing) if status.success() => {
                String::from_utf8(listing).map_err(|_| "git lists a name that is not in UTF-8")
            }
            Some(_) => Err(FAILED),
        }
    }
}

/// Gives a failure that says only that git failed the words that fit where it did.
fn instead(why: Failure, words: Failure) -> Failure {
    if why == FAILED { words } else { why }
}

/// Whether anything stands where git would put a file, a file in place of one of its folders included.
fn in_the_way(path: &Path) -> bool {
    path.symlink_metadata()
        .map_or_else(|error| in_place(&error), |_| true)
}

/// Whether a file or a folder may be there although it cannot be read.
fn in_place(error: &std::io::Error) -> bool {
    error.kind() != std::io::ErrorKind::NotFound
}
