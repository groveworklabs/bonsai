//! The guard: answers whether a shell command may run without the user being asked. The forms it knows, and the answer
//! to each, are in `engine/guard-list.md`; the two change together.

use std::collections::BTreeSet;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::shell::{self, PRINTERS, UNKNOWN, Word};

/// More than any system takes as one command, so what is over it is asked about unread.
const LARGEST_INPUT: u64 = 4 << 20;
/// Enough to name what would be lost; the rest is only counted.
const LARGEST_LISTING: u64 = 1 << 20;
/// For everything the guard asks git. The launcher stops the engine after two seconds.
const GIT_TIME: Duration = Duration::from_millis(1500);
const NAMES_SHOWN: usize = 5;
const LONGEST_NAME: usize = 100;

const RESET: &str = "git reset --hard";
const CLEAN: &str = "git clean";
const CHECKOUT: &str = "git checkout -- <paths>";

/// Subcommands that leave the files, the index and `HEAD` as they are.
const READERS: [&str; 12] = [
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
            "This command is too long for Bonsai's guard to read.",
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
    let Some(found) = find(command) else {
        let reason = "Bonsai's guard cannot follow this command: it nests too deep.";
        return Some((if subagent { "deny" } else { "ask" }, reason.to_owned()));
    };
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
    let repository = Repository {
        folder,
        deadline: Instant::now() + GIT_TIME,
    };
    let mut reasons: Vec<String> = Vec::new();
    for listed in &found {
        let form = listed.form;
        let reason = if let Some(why) = listed.unclear {
            format!("Bonsai's guard cannot tell what `{form}` would destroy here: {why}.")
        } else {
            match repository.at_risk(listed) {
                None => format!(
                    "Bonsai's guard cannot tell what `{form}` would destroy here: it cannot read a git repository in \
                     this folder."
                ),
                Some(work) if work.is_empty() => continue,
                Some(work) => format!("`{form}` would destroy {}.", work.describe()),
            }
        };
        if !reasons.contains(&reason) {
            reasons.push(reason);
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
    /// An earlier git command may turn one kind of work into another first, as `git add` does.
    after_change: bool,
}

enum Destroys {
    /// Changes to tracked files in these paths, and untracked files that stand where the tree puts a file.
    Changes {
        tree: Option<String>,
        /// Whether what is staged is lost too.
        staged: bool,
        paths: Vec<String>,
    },
    /// The files `git clean` removes when it is given these arguments.
    Untracked {
        forced: bool,
        arguments: Vec<String>,
    },
}

/// Every listed form in a command, or nothing when the command nests too deep to follow.
fn find(command: &str) -> Option<Vec<Listed>> {
    let mut found = Vec::new();
    let mut changed = false;
    let mut unstashed = false;
    for command in shell::commands(command)? {
        let words = &command.words;
        if PRINTERS.contains(&words[0].program()) {
            continue;
        }
        let git = words.iter().position(|word| word.program() == "git");
        let unknown_program = git.is_none() && words[0].program().contains(UNKNOWN);
        let Some(at) = git.or(unknown_program.then_some(0)) else {
            continue;
        };
        let call = Call::new(&words[at + 1..]);
        let Some((subcommand, arguments)) = call.arguments.split_first() else {
            continue;
        };
        let mut arguments: Vec<&str> = arguments.iter().map(|word| word.text.as_str()).collect();
        // It adds arguments that only it knows.
        if at > 0 && words[0].program() == "xargs" {
            arguments.push("\0");
        }
        let listed = match subcommand.text.as_str() {
            "reset" => reset(&arguments),
            "clean" => clean(&arguments, call.unforced),
            "checkout" => checkout(&arguments),
            unknown if unknown.contains(UNKNOWN) && !unknown_program => Some((
                "git",
                Destroys::Untracked {
                    forced: true,
                    arguments: Vec::new(),
                },
            )),
            other => {
                unstashed |= other == "stash"
                    && arguments
                        .iter()
                        .any(|word| ["pop", "apply", "branch"].contains(word));
                changed |= !READERS.contains(&other);
                None
            }
        };
        let Some((form, destroys)) = listed else {
            // An ordinary reset unstages, which leaves what was staged to the next command.
            changed |= subcommand.text == "reset" || subcommand.text == "checkout";
            continue;
        };
        let from_variable = words[at..].iter().any(|word| {
            word.variable
                && (word.text.starts_with('-')
                    || word.program() == "git"
                    || word.text == subcommand.text)
        });
        let unclear = if command.nested {
            Some("it is in a substitution, or in text that another shell runs")
        } else if from_variable || unknown_program || subcommand.text.contains(UNKNOWN) {
            Some("part of the command is in a variable or a substitution")
        } else if at > 0 {
            Some("another program runs it")
        } else if command.elsewhere || call.elsewhere {
            Some("the command changes the folder or names another repository first")
        } else if unstashed {
            Some("the command takes work out of the stash first")
        } else {
            None
        };
        found.push(Listed {
            form,
            destroys,
            unclear,
            after_change: changed,
        });
    }
    Some(found)
}

/// The words after `git`, without git's own options.
struct Call<'a> {
    /// The subcommand, and what follows it.
    arguments: &'a [Word],
    elsewhere: bool,
    /// A setting on the command line may let `git clean` run without force.
    unforced: bool,
}

impl<'a> Call<'a> {
    fn new(words: &'a [Word]) -> Self {
        let mut elsewhere = false;
        let mut unforced = false;
        let mut at = 0;
        while let Some(word) = words.get(at).filter(|word| word.text.starts_with('-')) {
            let option = word.text.as_str();
            elsewhere |= ["-C", "--git-dir", "--work-tree"]
                .iter()
                .any(|other| option.split('=').next() == Some(other));
            at += 1;
            if [
                "-C",
                "-c",
                "--git-dir",
                "--work-tree",
                "--namespace",
                "--config-env",
                "--attr-source",
            ]
            .contains(&option)
            {
                unforced |= words.get(at).is_some_and(|value| {
                    value
                        .text
                        .to_ascii_lowercase()
                        .starts_with("clean.requireforce")
                });
                at += 1;
            }
        }
        Self {
            arguments: words.get(at..).unwrap_or_default(),
            elsewhere,
            unforced,
        }
    }
}

type Form = Option<(&'static str, Destroys)>;

fn reset(arguments: &[&str]) -> Form {
    let mut hard = None;
    let mut target = None;
    for word in arguments.iter().take_while(|word| **word != "--") {
        if is(word, "--hard") {
            hard = Some(true);
        } else if ["--soft", "--mixed", "--keep", "--merge", "--patch"]
            .iter()
            .any(|mode| is(word, mode))
            || *word == "-p"
        {
            hard = Some(false);
        } else if !word.starts_with('-') {
            target.get_or_insert(*word);
        }
    }
    // Text only the shell knows may be the option itself.
    let may_be_hard = || {
        arguments
            .iter()
            .take_while(|word| **word != "--")
            .any(|word| word.starts_with(UNKNOWN))
    };
    hard.unwrap_or_else(may_be_hard).then(|| {
        (
            RESET,
            Destroys::Changes {
                tree: target.map(str::to_owned),
                staged: true,
                paths: Vec::new(),
            },
        )
    })
}

fn clean(arguments: &[&str], unforced: bool) -> Form {
    let mut forced = unforced;
    let mut options: Vec<String> = Vec::new();
    let mut paths = Vec::new();
    let mut words = arguments.iter();
    while let Some(word) = words.next() {
        if *word == "--" {
            paths.extend(words.by_ref());
        } else if is(word, "--dry-run") {
            return None;
        } else if is(word, "--force") {
            forced = true;
            options.push("-f".to_owned());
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
            options.extend(["-d", "-x"].map(str::to_owned));
            paths.push(word);
        } else if let Some(letters) = word.strip_prefix('-') {
            for (at, letter) in letters.char_indices() {
                match letter {
                    'n' => return None,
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
                    _ => {}
                }
            }
        } else {
            paths.push(word);
        }
    }
    // Without a pattern that only the shell knows, more is listed and not less.
    options.retain(|option| !option.contains(UNKNOWN));
    options.push("--".to_owned());
    options.extend(pathspecs(&paths));
    Some((
        CLEAN,
        Destroys::Untracked {
            forced,
            arguments: options,
        },
    ))
}

fn checkout(arguments: &[&str]) -> Form {
    let (before, paths) = match arguments.iter().position(|word| *word == "--") {
        Some(at) => (&arguments[..at], &arguments[at + 1..]),
        // No name of a branch or a commit starts with a dot, so this is a path that needs no `--`.
        None => arguments.split_at(arguments.iter().position(|word| word.starts_with('.'))?),
    };
    let tree = before.iter().find(|word| !word.starts_with('-'));
    (!paths.is_empty()).then(|| {
        (
            CHECKOUT,
            Destroys::Changes {
                tree: tree.map(|tree| (*tree).to_owned()),
                staged: tree.is_some(),
                paths: pathspecs(&paths.iter().collect::<Vec<_>>()),
            },
        )
    })
}

/// Whether a word is a long option, which git lets one shorten.
fn is(word: &str, option: &str) -> bool {
    word.len() > 2 && option.starts_with(word)
}

/// The paths as git takes them. When the shell would expand one that the guard cannot, they are the whole repository.
fn pathspecs(paths: &[&&str]) -> Vec<String> {
    if paths
        .iter()
        .any(|path| path.contains([UNKNOWN, '{']) || path.starts_with('~'))
    {
        return vec![":/".to_owned()];
    }
    paths.iter().map(|path| (**path).to_owned()).collect()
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
                .map(|name| plain(name))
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

/// A file's name, fit to stand in a question whatever it holds.
fn plain(name: &str) -> String {
    let mut plain: String = name
        .chars()
        .take(LONGEST_NAME)
        .map(|next| if next.is_control() { '?' } else { next })
        .collect();
    if name.chars().nth(LONGEST_NAME).is_some() {
        plain.push('…');
    }
    plain
}

struct Repository<'a> {
    folder: Option<&'a str>,
    deadline: Instant,
}

impl Repository<'_> {
    /// What a listed form would destroy, or nothing when git does not say in time.
    fn at_risk(&self, listed: &Listed) -> Option<Work> {
        // Fails outside a work tree, where `git diff` would compare two folders.
        let top = self.git(&["rev-parse", "--show-toplevel"])?;
        let top = Path::new(top.strip_suffix('\n')?);
        let mut work = Work::default();
        match &listed.destroys {
            Destroys::Changes {
                tree,
                staged,
                paths,
            } => {
                let tree = tree.as_deref().unwrap_or("HEAD");
                let base = staged.then_some("HEAD");
                work.changed =
                    self.names(&["diff", "--no-relative", "--name-only", "-z"], base, paths)?;
                if tree.contains(UNKNOWN) {
                    work.untracked = self.untracked()?;
                } else if *staged && tree != "HEAD" {
                    let added = [
                        "diff",
                        "--no-relative",
                        "--no-renames",
                        "--diff-filter=A",
                        "--name-only",
                        "-z",
                        "HEAD",
                    ];
                    work.untracked = self.names(&added, Some(tree), paths)?;
                    work.untracked.retain(|name| in_the_way(&top.join(name)));
                }
            }
            Destroys::Untracked { forced, arguments } => {
                if !forced
                    && self.git(&[
                        "config",
                        "--type=bool",
                        "--default=true",
                        "clean.requireForce",
                    ])? != "false\n"
                {
                    return Some(work);
                }
                // The dry run comes first and nothing in `arguments` undoes it: `clean` builds them, one by one.
                let mut dry_run = vec!["clean", "--dry-run"];
                dry_run.extend(arguments.iter().map(String::as_str));
                work.untracked = self
                    .git(&dry_run)?
                    .lines()
                    .filter_map(|line| line.strip_prefix("Would remove "))
                    .map(str::to_owned)
                    .collect();
            }
        }
        if listed.after_change {
            work.changed.extend(self.names(
                &["diff", "--no-relative", "--name-only", "-z"],
                Some("HEAD"),
                &[],
            )?);
            work.untracked.extend(self.untracked()?);
        }
        Some(work)
    }

    fn untracked(&self) -> Option<BTreeSet<String>> {
        let everywhere = [":/".to_owned()];
        self.names(
            &["ls-files", "--others", "--exclude-standard", "-z"],
            None,
            &everywhere,
        )
    }

    /// The names a git command lists for a revision and paths.
    fn names(
        &self,
        command: &[&str],
        revision: Option<&str>,
        paths: &[String],
    ) -> Option<BTreeSet<String>> {
        let mut arguments = command.to_vec();
        // A revision that starts with a dash would be read as an option.
        arguments.extend(revision.is_some().then_some("--end-of-options"));
        arguments.extend(revision);
        arguments.push("--");
        arguments.extend(paths.iter().map(String::as_str));
        let listing = self.git(&arguments)?;
        Some(listing.split_terminator('\0').map(str::to_owned).collect())
    }

    /// What a git command prints, up to a limit, or nothing when it fails or takes too long.
    fn git(&self, arguments: &[&str]) -> Option<String> {
        let mut child = Command::new("git")
            // The repository's own monitor is a program that would run, and one that git may leave running.
            .args(["-c", "core.fsmonitor=false", "-c", "core.quotePath=false"])
            .args(arguments)
            .current_dir(self.folder?)
            // Read in one language, write nothing, fetch nothing.
            .env("LC_ALL", "C")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdout = child.stdout.take()?;
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let mut listing = Vec::new();
            let read = stdout.take(LARGEST_LISTING).read_to_end(&mut listing);
            let _ = sender.send(read.map(|_| listing));
        });
        let left = self.deadline.saturating_duration_since(Instant::now());
        let Ok(Ok(listing)) = receiver.recv_timeout(left) else {
            let _ = child.kill();
            return None;
        };
        let cut = listing.len() as u64 == LARGEST_LISTING;
        (cut || child.wait().ok()?.success())
            .then(|| String::from_utf8_lossy(&listing).into_owned())
    }
}

/// Whether anything stands where git would put a file, a file in place of one of its folders included.
fn in_the_way(path: &Path) -> bool {
    path.symlink_metadata().map_or_else(
        |error| error.kind() != std::io::ErrorKind::NotFound,
        |_| true,
    )
}
