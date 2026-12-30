//! The guard: answers whether a shell command may run without the user being asked. The forms it knows, and the answer
//! to each, are in `docs/guard-list.md`; the two change together.

mod commits;
mod forms;
mod history;
mod repository;

use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::shell::{self, MOST_STEPS, PREFIXES, PRINTERS, UNKNOWN};
use forms::{CLEAN, Call, Destroys, Form, Loses, Overwrite, dashed, hides_exclusion};
use history::Step;
use repository::{Failure, Git, Repository};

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
const HARMLESS: [&str; 19] = [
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
    "worktree",
    "reflog",
    "gc",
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

/// The most characters a hook of Bonsai's prints, which is what Claude Code hands on of it.
const LONGEST_OUTPUT: usize = 5_000;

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
    let git = Git::new(Instant::now() + GIT_TIME);
    let found = if command.len() > LONGEST_COMMAND {
        Err("is too long")
    } else {
        find(command, folder).ok_or("nests too deep, or takes too long to follow")
    };
    let (mut found, steps) = match found {
        Ok(found) => found,
        Err(why) => {
            let reason = format!("Bonsai's guard cannot read this command: it {why}. Split it.");
            return Some((if subagent { "deny" } else { "ask" }, reason));
        }
    };
    found.retain(|listed| !listed.repository(folder, &git).switches(listed));
    if subagent {
        let refused = found.iter().find(|listed| {
            !listed.form.ordinary || !listed.reasons(&steps, folder, &git).is_empty()
        });
        let form = refused?.form.name;
        return Some((
            "deny",
            format!(
                "Bonsai's guard refuses `{form}` from a subagent, because it can destroy work and only the user can \
                 agree to that. Do not get the same result another way. Report that it is needed, and leave it to the \
                 main agent."
            ),
        ));
    }
    let mut reasons: Vec<String> = Vec::new();
    for listed in &found {
        for reason in listed.reasons(&steps, folder, &git) {
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        }
    }
    let reason = whole(&reasons)?;
    Some(("ask", reason))
}

/// All the reasons, or as many as the output of a hook has room for and the number of the others.
fn whole(reasons: &[String]) -> Option<String> {
    (1..=reasons.len()).rev().find_map(|shown| {
        let mut text = reasons[..shown].join(" ");
        match reasons.len() - shown {
            0 => {}
            more => text += &format!(" There is no room for {more} more of what it would do."),
        }
        // One alone has room: each name in it is cut, and there are few.
        (shown == 1 || output("ask", &text).chars().count() < LONGEST_OUTPUT).then_some(text)
    })
}

/// Something that a form destroys.
struct Loss {
    /// What the command would do, in words that follow "would".
    what: String,
    /// Why the guard cannot tell whether it does.
    unsure: Option<&'static str>,
}

impl Loss {
    fn sure(what: String) -> Self {
        Self { what, unsure: None }
    }
}

/// A listed form that a command holds.
struct Listed {
    form: Form,
    /// Why reading the repository would not tell what is lost.
    unclear: Option<&'static str>,
    /// It tells git to go into submodules, or holds a word before any `--` that only the shell knows and that may.
    recurses: bool,
    before: Before,
    /// The folders git is told to go to, one after the other, when the command says which repository it runs in.
    within: Option<Vec<String>>,
    /// How many of the steps stand before it.
    steps: usize,
    chain: Option<usize>,
}

impl Listed {
    /// The repository it runs in, which it says where nothing makes it `unclear`.
    fn repository<'a>(&'a self, folder: Option<&'a str>, git: &'a Git) -> Repository<'a> {
        Repository {
            git,
            folder,
            within: self.within.as_deref().unwrap_or_default(),
        }
    }

    /// What the question says about it, which is nothing when it loses nothing.
    fn reasons(&self, steps: &[Step], folder: Option<&str>, git: &Git) -> Vec<String> {
        let form = self.form.name;
        let maybe = self.form.maybe.then_some(IN_VARIABLE);
        match self.losses(&self.repository(folder, git), &steps[..self.steps]) {
            Err(why) => vec![format!(
                "Bonsai's guard cannot tell what `{form}` would destroy here: {why}."
            )],
            Ok(losses) => losses
                .into_iter()
                .map(|Loss { what, unsure }| match unsure.or(maybe) {
                    None => format!("`{form}` would {what}."),
                    Some(why) => {
                        format!("Bonsai's guard cannot tell whether this would {what}: {why}.")
                    }
                })
                .collect(),
        }
    }

    fn losses(&self, repository: &Repository, steps: &[Step]) -> Result<Vec<Loss>, Failure> {
        // It is asked about whatever it may do there.
        if let Destroys::Always(what) = &self.form.destroys {
            return Ok(vec![Loss::sure((*what).to_owned())]);
        }
        if let Some(why) = self.unclear {
            return Err(why);
        }
        if !matches!(
            self.form.destroys,
            Destroys::Changes(_) | Destroys::Untracked { .. }
        ) {
            let changed = self.before.changed || !steps.is_empty();
            let destroys = &self.form.destroys;
            return history::losses(repository, steps, self.chain, destroys, changed);
        }
        let (work, in_the_way) = repository.at_risk(self)?;
        let undone = |step: &Step| matches!(step.act, commits::Act::Resets { keeps: true, .. });
        let undone = if steps.iter().any(undone) {
            history::losses(repository, steps, self.chain, &self.form.destroys, false)?
        } else {
            Vec::new()
        };
        let fetches = "an earlier part of the command fetches commits";
        let works = [(work, None), (in_the_way, Some(fetches))].into_iter();
        Ok(works
            .filter(|(work, _)| !work.is_empty())
            .map(|(work, unsure)| Loss {
                what: format!("destroy {}", work.describe()),
                unsure,
            })
            .chain(undone)
            .collect())
    }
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

/// Every listed form in a command and every step that stands before one, or nothing when the command is too hard to
/// follow.
fn find(command: &str, folder: Option<&str>) -> Option<(Vec<Listed>, Vec<Step>)> {
    let reading = shell::read(command)?;
    let start = reading.start.as_deref();
    let strayed = start.is_some_and(|start| !same_folder(folder.unwrap_or_default(), start));
    let mut found = Vec::new();
    let mut acts: Vec<Step> = Vec::new();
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
                    .is_some_and(|call| call.unknown || !call.forms(fed(*at), unforced).is_empty())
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
        let earlier = before;
        let (at, call, forms) = if let Some(at) = git {
            let Some(call) = Call::new(&words[at..]) else {
                if fed(at) {
                    found.push(unnamed("another program gives it its arguments"));
                }
                continue;
            };
            let forms = call.forms(fed(at), unforced);
            if call.unknown {
                found.push(unnamed(
                    "its subcommand is in a variable, a substitution, a pattern or a setting, or after an option the guard does not \
                     know",
                ));
                continue;
            }
            let of_files = |form: &Form| {
                matches!(
                    form.destroys,
                    Destroys::Changes(_) | Destroys::Untracked { .. }
                )
            };
            if !forms.iter().any(of_files) {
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
            (at, call, forms)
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
                let forms = call.hidden_forms();
                (!forms.is_empty()).then_some((at, call, forms))
            });
            let Some(hidden) = hidden else {
                continue;
            };
            hidden
        };
        let from_variable = words[at].unknown()
            || words[at..].iter().any(|word| {
                word.variable
                    && (word.text.starts_with('-')
                        || word.program() == "git"
                        || word.text == call.subcommand)
            });
        let elsewhere = command.elsewhere || strayed;
        let within = call.within.clone().filter(|_| !elsewhere);
        let within =
            within.map(|within| start.map(str::to_owned).into_iter().chain(within).collect());
        let steps = acts.len();
        for form in forms {
            let of_files = matches!(
                form.destroys,
                Destroys::Changes(_) | Destroys::Untracked { .. }
            );
            // It may turn out to switch to a branch, and `git reset --merge` is careful and may move `HEAD` too.
            let moves = matches!(&form.destroys, Destroys::Changes(to) if to.switches || to.undecided || to.careful);
            let restages = call.subcommand == "restore"
                && matches!(&form.destroys, Destroys::Changes(to) if to.loses == Loses::All);
            let unclear = if command.nested {
                Some("it is in a substitution, or in text that another shell runs")
            } else if from_variable || (form.name == CLEAN && hides_exclusion(&words[at..])) {
                Some(IN_VARIABLE)
            } else if at > 0 {
                Some("another program runs it")
            } else if elsewhere || call.elsewhere {
                Some("the command changes the folder or names another repository first")
            } else if command.settings || call.settings || configured {
                Some("it carries a setting or an option that may change what git does")
            } else if of_files && call.takes_skipped() {
                Some(
                    "it takes files that git was told to skip, and git does not list a change to those",
                )
            } else if of_files && unstashed {
                Some("the command takes work out of the stash first")
            } else {
                None
            };
            found.push(Listed {
                form,
                unclear,
                recurses: call.recurses() || call.subcommand == "rm",
                before: earlier,
                within: within.clone(),
                steps,
                chain: command.chain,
            });
            before.changed |= moves || restages;
            before.moved |= moves;
        }
        acts.extend(commits::acts(&call).into_iter().map(|act| Step {
            act,
            within: within.clone(),
            chain: command.chain,
        }));
    }
    Some((found, acts))
}

/// Stands for a form that the guard cannot name.
fn unnamed(why: &'static str) -> Listed {
    Listed {
        form: Form {
            name: "git",
            destroys: Destroys::Changes(Overwrite {
                from: None,
                paths: Vec::new(),
                loses: Loses::All,
                careful: false,
                switches: false,
                undecided: false,
            }),
            maybe: false,
            ordinary: false,
        },
        unclear: Some(why),
        recurses: false,
        before: Before::default(),
        within: None,
        steps: 0,
        chain: None,
    }
}

/// Whether a shell's `cd` ends up where the system does. The system follows a link before it takes the `..` behind it,
/// and a shell takes both out of the text. It may know its own folder by another name than Claude Code gives.
fn same_folder(folder: &str, path: &str) -> bool {
    if !Path::new(path)
        .components()
        .any(|part| part == Component::ParentDir)
    {
        return true;
    }
    let by_system = |path: &Path| path.canonicalize().ok();
    let by_shell = |from: &Path| {
        let mut to = PathBuf::new();
        for part in from.join(path).components() {
            if part == Component::ParentDir {
                to.pop();
            } else {
                to.push(part);
            }
        }
        by_system(&to)
    };
    let folder = Path::new(folder);
    let known = std::env::var_os("PWD").map(PathBuf::from);
    let known = known.filter(|known| by_system(known) == by_system(folder));
    let to = by_system(&folder.join(path));
    to.is_some() && by_shell(folder) == to && known.is_none_or(|known| by_shell(&known) == to)
}
