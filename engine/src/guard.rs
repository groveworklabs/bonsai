//! The guard: answers whether a shell command may run without the user being asked. The forms it knows, and the answer
//! to each, are in `docs/guard-list.md`; the two change together.

mod forms;
mod repository;

use std::io::Read;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::shell::{self, MOST_STEPS, PREFIXES, PRINTERS, UNKNOWN};
use forms::{
    CHECKOUT, CLEAN, Call, Destroys, RESET, checkout, clean, dashed, hides, hides_exclusion,
    hides_word, is, reset,
};
use repository::{Repository, Work};

/// More than any system takes as one command, so what is over it is asked about unread.
const LARGEST_INPUT: u64 = 4 << 20;
/// A longer command is asked about unread, so that reading one takes a bounded time.
const LONGEST_COMMAND: usize = 64 << 10;
/// For reading the command and everything the guard asks git.
const GIT_TIME: Duration = Duration::from_millis(1500);
// The launcher stops the engine after two seconds, and the command would then run unasked. A test in `tests/pin.rs`
// holds the launcher to those two.
const _: () = assert!(GIT_TIME.as_millis() < 2000);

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

const IN_VARIABLE: &str = "part of the command is in a variable, a substitution or a pattern";

/// More words named `git` than this in one command are not tried one by one.
const MOST_GITS: usize = 8;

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
