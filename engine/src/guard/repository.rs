//! Reads what a listed form would destroy in the repository it runs in.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{BufRead, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::time::Instant;

use super::commits::is_no;
use super::forms::{Destroys, Loses, Overwrite, hides_word, pathspecs};
use super::history::{FETCHES, History, Tip};
use super::{Fetched, IN_VARIABLE, Listed, Loss};
use crate::shell::UNKNOWN;

/// Enough to name what would be lost; the rest is only counted.
const LARGEST_LISTING: u64 = 1 << 20;
/// The index is read whole and hardly any of it is kept.
const LARGEST_INDEX: u64 = 64 << 20;
const NAMES_SHOWN: usize = 5;
/// Reads the name of each setting, after where it stands.
const SETTINGS: [&str; 5] = ["config", "--list", "--show-scope", "--name-only", "-z"];
/// Fails when git does not know how to read a partial clone without a fetch. It reads no repository.
const STAYS: [&str; 2] = ["--no-lazy-fetch", "version"];
/// Counted as the answer writes them, where a character that does not show takes several.
const LONGEST_NAME: usize = 100;

const UNTRACKS: Failure = "an earlier part of the command may make git stop tracking them";
const LEFT: Failure =
    "this clone may have left some of the files at its remote, and the guard fetches nothing";
const IN_SUBMODULE: &str = "it may reach into a submodule, which the guard does not read";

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

#[derive(Default)]
pub(super) struct Work {
    changed: BTreeSet<String>,
    untracked: BTreeSet<String>,
    ignored: BTreeSet<String>,
}

impl Work {
    pub(super) fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.untracked.is_empty() && self.ignored.is_empty()
    }

    pub(super) fn describe(&self) -> String {
        let kinds = [
            ("uncommitted changes to", &self.changed),
            ("files git does not track:", &self.untracked),
            ("files git ignores:", &self.ignored),
        ];
        let kinds: Vec<_> = kinds
            .into_iter()
            .filter(|(_, names)| !names.is_empty())
            .map(|(kind, names)| format!("{kind} {}", named(names)))
            .collect();
        kinds.join(", and ")
    }
}

/// The first few names, in quotes, and how many there are beside them.
pub(super) fn named<'a>(names: impl IntoIterator<Item = &'a String>) -> String {
    first_few(names.into_iter().map(|name| quoted(name)))
}

/// The first few of these texts, and how many there are beside them.
pub(super) fn first_few(mut texts: impl Iterator<Item = String>) -> String {
    let shown: Vec<String> = texts.by_ref().take(NAMES_SHOWN).collect();
    let more = match texts.count() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!("{}{more}", shown.join(", "))
}

/// A name in quotes, so that it reads as data. Every character that does not show is escaped.
pub(super) fn quoted(name: &str) -> String {
    let mut length = 0;
    let shown = name.chars().take_while(|next| {
        length += next
            .escape_debug()
            .map(|next| if next == '\\' { 2 } else { 1 })
            .sum::<usize>();
        length <= LONGEST_NAME
    });
    let mut short: String = shown.collect();
    if short.len() < name.len() {
        short.push('…');
    }
    format!("{short:?}")
}

/// What the guard has asked git until now.
pub(super) struct Git {
    deadline: Instant,
    /// The answers, by the folders and the words of each call. Nothing changes while the guard reads.
    answers: RefCell<HashMap<Vec<String>, Result<String, Failure>>>,
}

impl Git {
    pub(super) fn new(deadline: Instant) -> Self {
        Self {
            deadline,
            answers: RefCell::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Repository<'a> {
    pub(super) git: &'a Git,
    pub(super) folder: Option<&'a str>,
    /// The folders git goes to from there, resolved by git as it does for the command.
    pub(super) within: &'a [String],
}

/// A folder with a branch of its own.
pub(super) struct Worktree {
    pub(super) path: String,
    /// The commit it stands at when it is on no branch.
    pub(super) detached: Option<String>,
}

/// Why git gave no answer. The guard then asks, and gives the reason.
pub(super) type Failure = &'static str;
pub(super) const FAILED: Failure = "git cannot read this repository";
/// Git found nothing, where it says so apart from a failure.
const NO_MATCH: Failure = "git finds nothing";
const SLOW: Failure = "git did not answer in time";

/// Where the files come from that git puts in the folder.
enum Source {
    Index,
    Head,
    Commit(String),
    /// A commit that the guard does not know, for this reason.
    Unknown(Failure),
    /// A name that an earlier fetch may move.
    Fetched,
    /// A name that git does not know here.
    Missing,
    /// A branch that more than one remote has. A setting may say which one git takes.
    Several,
}

impl Repository<'_> {
    /// The files that a listed form would destroy where the earlier parts of the command leave the repository.
    pub(super) fn at_risk(
        &self,
        listed: &Listed,
        history: &mut History,
    ) -> Result<Vec<Loss>, Failure> {
        self.top()?;
        let before = &listed.before;
        let (within, mut work, doubtful, why) = match &listed.form.destroys {
            Destroys::Changes(overwrite) => {
                let overwrite = self.decide(overwrite, before.fetched, Some(history))?;
                if overwrite.loses == Loses::Nothing {
                    return if self.removes_submodule(&overwrite)? {
                        Err(IN_SUBMODULE)
                    } else {
                        Ok(Vec::new())
                    };
                }
                let (work, doubtful, why) = self.overwritten(listed, &overwrite, history)?;
                // Git keeps a change that is not staged, and no earlier part has staged one.
                if overwrite.loses == Loses::Staged && !before.staged {
                    return Ok(losses(work, doubtful, why));
                }
                (overwrite.paths, work, doubtful, why)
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
                    return Ok(Vec::new());
                }
                self.names_no_filter()?;
                let laid = history.laid();
                let commits = laid.as_ref().and_then(Option::as_deref);
                // With force given twice, it removes a submodule that an earlier part took out of the index.
                let twice = options.iter().filter(|option| *option == "-f").count() > 1;
                if (twice || listed.recurses)
                    && (before.changed || laid.is_some())
                    && self.may_lack_submodule(commits.filter(|_| !before.changed))?
                {
                    return Err(IN_SUBMODULE);
                }
                let mut work = Work {
                    untracked: self.cleaned(options, paths)?,
                    ..Work::default()
                };
                let mut doubtful = Work::default();
                if laid.is_some() {
                    let exposed = self.exposed(options, paths, &work.untracked, commits)?;
                    // A mix may leave out any of them, and a fetch may bring other rules.
                    if history.lays_one() {
                        work.untracked.extend(exposed.untracked);
                        work.ignored = exposed.ignored;
                    } else {
                        doubtful = exposed;
                    }
                }
                let mut lost = losses(work, doubtful, history.doubt());
                // Git keeps a file that it tracks.
                if before.untracks {
                    let changed = Work {
                        changed: self.changed(paths, Loses::All)?,
                        ..Work::default()
                    };
                    lost.extend(losses(Work::default(), changed, UNTRACKS));
                }
                return Ok(lost);
            }
            _ => return Ok(Vec::new()),
        };
        if before.changed {
            work.changed.extend(self.changed(&within, Loses::All)?);
        }
        Ok(losses(work, doubtful, why))
    }

    /// The files that `git clean` would remove now, with these options and paths.
    fn cleaned(&self, options: &[String], paths: &[String]) -> Result<BTreeSet<String>, Failure> {
        // The dry run comes first and nothing in `options` undoes it: `clean` builds them, one by one.
        let mut dry_run = vec!["clean", "--dry-run"];
        dry_run.extend(options.iter().map(String::as_str));
        dry_run.push("--");
        dry_run.extend(paths.iter().map(String::as_str));
        let listing = self.git(&dry_run)?;
        let names = listing
            .lines()
            .filter_map(|line| line.strip_prefix("Would remove "));
        Ok(names.map(str::to_owned).collect())
    }

    /// What `git clean` would remove besides what it would `now`, with the files of these commits in the folder or mixed
    /// there. They may ignore less, or have a file in a folder that only holds others now. Without a list it may be any.
    fn exposed(
        &self,
        options: &[String],
        paths: &[String],
        now: &BTreeSet<String>,
        commits: Option<&[&str]>,
    ) -> Result<Work, Failure> {
        let mut work = Work::default();
        let Some(head) = self.commit("HEAD")? else {
            return Ok(work);
        };
        let others = commits.unwrap_or_default();
        let has = |letter: &str| options.iter().any(|option| option == letter);
        // Below a path, git goes into every folder.
        let everywhere = has("-d") || !paths.is_empty();
        let folders = ["-d".to_owned()];
        if !everywhere {
            let all = self.cleaned(&[options, &folders].concat(), paths)?;
            work.untracked = beside(all, now);
        }
        if !has("-x") {
            let all = others.iter().copied().chain([head.as_str()]);
            let rules = self.ignore_rules(&all.collect())?;
            let here = &rules[head.as_str()];
            let there = others.iter().map(|commit| &rules[commit]);
            let there: BTreeSet<_> = there.filter(|there| *there != here).collect();
            if commits.is_none() || !there.is_empty() {
                let own = self.own_rules()?;
                // The rules of a commit take the place of those in the folder, and the user's options count after them.
                let cleaned = |kind: &str, rules: &[String]| {
                    let given = options.iter().filter(|option| *option != "-X").cloned();
                    let kind = [kind.to_owned()];
                    let options = [&kind, &own[..], rules, &folders, &given.collect::<Vec<_>>()];
                    self.cleaned(&options.concat(), paths)
                };
                let kind = if has("-X") { "-X" } else { "-x" };
                let here = cleaned(kind, here)?;
                let mut all = BTreeSet::new();
                if commits.is_none() {
                    all = cleaned("-x", &[])?;
                }
                for rules in there {
                    all.extend(cleaned(kind, rules)?);
                }
                let names = if has("-X") {
                    &mut work.untracked
                } else {
                    &mut work.ignored
                };
                names.extend(beside(all, &here));
            }
        }
        // Without `-d`, it goes only into a folder that has a tracked file.
        if commits.is_some() && !everywhere {
            fn folder(name: &str) -> Option<&str> {
                let above = || name.rsplit_once('/').map(|(folder, _)| folder);
                name.strip_suffix('/').or_else(above)
            }
            let names = work.untracked.iter().chain(&work.ignored);
            let within: BTreeSet<_> = names.filter_map(|name| folder(name)).collect();
            let mut tracked = BTreeSet::new();
            for commit in others {
                let listing = [
                    "--literal-pathspecs",
                    "ls-tree",
                    "-d",
                    "-t",
                    "--name-only",
                    "-z",
                ];
                let listing = listing.into_iter().chain([*commit, "--"]);
                let folders =
                    self.git(&listing.chain(within.iter().copied()).collect::<Vec<_>>())?;
                tracked.extend(folders.split_terminator('\0').map(str::to_owned));
            }
            for names in [&mut work.untracked, &mut work.ignored] {
                names.retain(|name| folder(name).is_none_or(|folder| tracked.contains(folder)));
            }
        }
        Ok(work)
    }

    /// The rules in each `.gitignore` of these commits, as options of `git clean`. Those deeper down come later and count
    /// more.
    fn ignore_rules<'c>(
        &self,
        commits: &BTreeSet<&'c str>,
    ) -> Result<BTreeMap<&'c str, Vec<String>>, Failure> {
        // `git grep` passes over a file that is not here.
        if self.partial()? {
            return Err(LEFT);
        }
        // Settings may change what it prints.
        let mut search = vec![
            "grep",
            "--no-recurse-submodules",
            "--no-color",
            "--no-line-number",
            "--no-column",
            "--full-name",
            "--text",
            "--basic-regexp",
            "-z",
            "-e",
            ".",
        ];
        search.extend(commits);
        search.extend(["--", ":(top,glob)**/.gitignore"]);
        let lines = match self.search(&search) {
            Err(NO_MATCH) => String::new(),
            lines => lines?,
        };
        let of = |commit: &str| {
            let mut rules: Vec<_> = lines
                .lines()
                .filter_map(|line| {
                    line.strip_prefix(commit)?
                        .strip_prefix(':')?
                        .split_once('\0')
                })
                .collect();
            rules.sort_by_key(|(file, _)| file.matches('/').count());
            let rules = rules.into_iter();
            rules
                .filter_map(|(file, rule)| exclusion(file, rule))
                .collect()
        };
        Ok(commits.iter().map(|commit| (*commit, of(commit))).collect())
    }

    /// The rules that are in no commit, in the same form: first those of the user, which count less than those of the
    /// repository.
    fn own_rules(&self) -> Result<Vec<String>, Failure> {
        let named = match self.git(&["config", "--type=path", "core.excludesFile"]) {
            Ok(name) => Some(self.top()?.join(name.trim_end_matches('\n'))),
            Err(FAILED) => {
                let folder = |name| std::env::var_os(name).filter(|value| !value.is_empty());
                let folder = folder("XDG_CONFIG_HOME").map(PathBuf::from);
                let home = || Some(PathBuf::from(std::env::var_os("HOME")?).join(".config"));
                folder.or_else(home).map(|folder| folder.join("git/ignore"))
            }
            Err(why) => return Err(why),
        };
        let mut rules = Vec::new();
        for file in named
            .into_iter()
            .chain([self.common()?.join("info/exclude")])
        {
            // Anything else might never end.
            if !file.is_file() {
                continue;
            }
            let mut text = Vec::new();
            let read = std::fs::File::open(file)
                .and_then(|file| file.take(LARGEST_LISTING).read_to_end(&mut text));
            if read.is_err() || text.len() as u64 == LARGEST_LISTING {
                return Err("it cannot read which files the user's own rules ignore");
            }
            let text = String::from_utf8_lossy(&text);
            rules.extend(
                text.lines()
                    .filter_map(|line| exclusion(".gitignore", line)),
            );
        }
        Ok(rules)
    }

    /// Whether one of these commits lacks a submodule that is checked out. Without a list it may be any.
    fn may_lack_submodule(&self, commits: Option<&[&str]>) -> Result<bool, Failure> {
        let submodules = self.submodules(&[])?;
        if submodules.is_empty() {
            return Ok(false);
        }
        let Some(commits) = commits else {
            return Ok(true);
        };
        for commit in commits {
            let kinds = self.kinds(commit, submodules.iter().map(String::as_str))?;
            if kinds.iter().filter(|kind| *kind == "commit").count() < submodules.len() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether a switch that keeps every change has something else in a submodule's place, as far as the names tell
    /// before the command runs. Otherwise git stops before it touches a change in one.
    fn removes_submodule(&self, switch: &Overwrite) -> Result<bool, Failure> {
        if self.submodules(&[])?.is_empty() {
            return Ok(false);
        }
        let name = switch.from.as_deref();
        let name = name.filter(|name| !name.contains(UNKNOWN));
        match name.map(|name| self.branch(name)).transpose()? {
            Some(Source::Commit(commit)) => self.replaces_submodule(&commit, &[]),
            _ => Ok(false),
        }
    }

    /// The files that git overwrites, those it may, and why the guard cannot tell.
    fn overwritten(
        &self,
        listed: &Listed,
        overwrite: &Overwrite,
        history: &mut History,
    ) -> Result<(Work, Work, Failure), Failure> {
        let mut work = Work::default();
        let mut doubtful = Work::default();
        let mut why = FETCHES;
        let Overwrite {
            paths,
            loses,
            careful,
            ..
        } = overwrite;
        self.names_no_filter()?;
        let before = &listed.before;
        let source = self.source(overwrite, before.fetched, history)?;
        // What was staged may have put something else in a submodule's place.
        let reaches = matches!(source, Source::Unknown(_) | Source::Fetched)
            || listed.recurses
            || before.staged
            || self.recurses()?;
        if reaches && !self.submodules(paths)?.is_empty() {
            return Err(IN_SUBMODULE);
        }
        match &source {
            Source::Missing => {
                return Err("the commit or branch it names is not in this repository");
            }
            Source::Several => return Err("more than one remote has a branch of that name"),
            Source::Commit(commit) if self.replaces_submodule(commit, paths)? => {
                return Err(IN_SUBMODULE);
            }
            _ => {}
        }
        work.changed = self.changed(paths, *loses)?;
        match &source {
            // Git stops at one of these when it is careful.
            Source::Fetched | Source::Unknown(_) if !careful => {
                doubtful.untracked = self.untracked(paths, false)?;
            }
            Source::Commit(commit) => work.untracked = self.in_the_way(commit, paths, *careful)?,
            // The listed changes leave out a file that git was told to stop tracking, because the index keeps that.
            Source::Head if *loses == Loses::Unstaged => {
                work.untracked = self.in_the_way("HEAD", paths, *careful)?;
            }
            _ => {}
        }
        // A file that the index then holds is a change to it.
        let indexed = history.indexed()?;
        if let Some(commit) = indexed.as_ref().and_then(Tip::exact) {
            work.untracked
                .extend(self.in_the_way(commit, paths, false)?);
        }
        let doubt = match source {
            Source::Unknown(doubt) => Some(doubt),
            _ => indexed
                .filter(|tip| tip.exact().is_none())
                .map(|_| history.doubt()),
        };
        // The commit may track a file that this one ignores, and git overwrites those in any case.
        if let Some(doubt) = doubt {
            why = doubt;
            let everywhere = [":/".to_owned()];
            let paths = if paths.is_empty() {
                &everywhere
            } else {
                &paths[..]
            };
            doubtful.ignored = self.cleaned(&["-d", "-X"].map(str::to_owned), paths)?;
        }
        if before.staged {
            doubtful.untracked.clear();
            work.untracked
                .extend(self.untracked(paths, before.ignored)?);
        }
        Ok((work, doubtful, why))
    }

    /// Where the files come from, by the names that git knows where the form runs.
    fn source(
        &self,
        overwrite: &Overwrite,
        fetched: Fetched,
        history: &mut History,
    ) -> Result<Source, Failure> {
        let Some(name) = overwrite.from.as_deref() else {
            return Ok(Source::Index);
        };
        if name.contains(UNKNOWN) {
            return Ok(Source::Unknown(IN_VARIABLE));
        }
        if names_shared_commit(name) {
            return Ok(Source::Unknown(
                "the guard does not look up the commit that two branches share",
            ));
        }
        if self.may_move(name, fetched)? {
            return Ok(Source::Fetched);
        }
        if name == "HEAD" {
            return Ok(Source::Head);
        }
        // A switch takes a branch before anything else.
        let branch = overwrite.switches.then(|| format!("refs/heads/{name}"));
        for name in branch.iter().map(String::as_str).chain([name]) {
            if let Some(tip) = history.names(name)? {
                let commit = tip.exact().map(str::to_owned);
                return Ok(commit.map_or_else(|| Source::Unknown(history.doubt()), Source::Commit));
            }
        }
        if overwrite.switches {
            return self.branch(name);
        }
        Ok(if self.is_tree(name)? {
            Source::Commit(name.to_owned())
        } else {
            Source::Missing
        })
    }

    /// What git switches to by a name: a branch before anything else, and a branch of a remote when there is nothing
    /// else.
    fn branch(&self, name: &str) -> Result<Source, Failure> {
        for name in [format!("refs/heads/{name}"), name.to_owned()] {
            if self.is_tree(&name)? {
                return Ok(Source::Commit(name));
            }
        }
        let of_remotes = format!("refs/remotes/*/{name}");
        let listing = self.git(&["for-each-ref", "--format=%(refname)", &of_remotes])?;
        let mut branches = listing.lines().map(str::to_owned);
        match (branches.next(), branches.next()) {
            (None, _) => Ok(Source::Missing),
            (Some(branch), None) => Ok(Source::Commit(branch)),
            _ => Ok(Source::Several),
        }
    }

    /// The untracked files that stand where a commit has one. When git is careful, only those it ignores.
    fn in_the_way(
        &self,
        commit: &str,
        paths: &[String],
        careful: bool,
    ) -> Result<BTreeSet<String>, Failure> {
        // Those the commit has and the index has not.
        let missing = [
            "diff",
            "--cached",
            "--no-relative",
            "--ignore-submodules=dirty",
            "--name-only",
            "-z",
            "--no-renames",
            "--diff-filter=D",
        ];
        let top = self.top()?;
        let mut names = self.names(&missing, Some(commit), paths)?;
        names.retain(|name| in_the_way(&top.join(name)));
        if careful && !names.is_empty() {
            let others = [
                "ls-files",
                "--others",
                "--exclude-standard",
                "--full-name",
                "-z",
            ];
            let others = self.names(&others, None, &[":/".to_owned()])?;
            names.retain(|name| !others.contains(name));
        }
        Ok(names)
    }

    /// Whether this may be a clone that has left files at its remote, for git to fetch when it needs them.
    fn partial(&self) -> Result<bool, Failure> {
        let settings = self.git(&SETTINGS)?;
        Ok(settings.split_terminator('\0').any(|name| {
            let ends = [".promisor", ".partialclonefilter"];
            name == "extensions.partialclone"
                || name.starts_with("remote.") && ends.iter().any(|end| name.ends_with(end))
        }))
    }

    /// Why the guard cannot tell, where git says only that it failed.
    pub(super) fn why(&self, why: Failure) -> Failure {
        if self.partial() == Ok(true) {
            instead(why, LEFT)
        } else {
            why
        }
    }

    /// Fails when the repository's own settings define a filter: a program that git runs when it compares the files.
    /// One in the user's settings is the user's own, such as the filter of git-lfs. Reading settings runs nothing.
    fn names_no_filter(&self) -> Result<(), Failure> {
        let settings = self.git(&SETTINGS)?;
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
        let within = submodules.iter().flat_map(|name| {
            let above = name.match_indices('/').map(|(end, _)| &name[..end]);
            above.chain([name.as_str()])
        });
        Ok(match self.kinds(tree, within) {
            // A tree that a clone has left at its remote may have one.
            Err(FAILED) => true,
            kinds => kinds?.iter().any(|kind| kind == "blob"),
        })
    }

    /// What kind of thing a tree has at each of these names, as far as it has one.
    fn kinds<'n>(
        &self,
        tree: &'n str,
        names: impl Iterator<Item = &'n str>,
    ) -> Result<Vec<String>, Failure> {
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
        arguments.extend(names);
        let entries = self.git(&arguments)?;
        let kinds = entries
            .split_terminator('\0')
            .filter_map(|entry| entry.split(' ').nth(1));
        Ok(kinds.map(str::to_owned).collect())
    }

    /// Whether a form only switches to a branch, and nothing shows that it destroys anything.
    pub(super) fn switches(&self, listed: &Listed) -> bool {
        let Destroys::Changes(overwrite) = &listed.form.destroys else {
            return false;
        };
        if overwrite.loses != Loses::Nothing {
            return false;
        }
        // Without the repository it runs in, one word after `git checkout` may be a file.
        if listed.within.is_none() {
            return overwrite.switches;
        }
        if overwrite.switches {
            return self.removes_submodule(overwrite) != Ok(true);
        }
        // Behind another program, a name that git does not know here may be a file.
        let known = |name: &str| listed.unclear.is_none() || self.is_tree(name) == Ok(true);
        self.decide(overwrite, listed.before.fetched, None)
            .is_ok_and(|decided| {
                decided.loses == Loses::Nothing
                    && decided.from.as_deref().is_some_and(known)
                    && self.removes_submodule(&decided) == Ok(false)
            })
    }

    /// Tells the commit from the paths where no `--` does, as git does. Alone, it is a branch to switch to.
    fn decide(
        &self,
        overwrite: &Overwrite,
        fetched: Fetched,
        history: Option<&History>,
    ) -> Result<Overwrite, Failure> {
        let taken = |from: Option<&str>, paths: Vec<String>| Overwrite {
            from: from.map(str::to_owned),
            paths,
            loses: if from.is_some() {
                Loses::All
            } else {
                Loses::Unstaged
            },
            undecided: false,
            ..*overwrite
        };
        let words = &overwrite.paths;
        if !overwrite.undecided {
            return Ok(Overwrite {
                paths: pathspecs(words),
                ..overwrite.clone()
            });
        }
        let (first, rest) = words.split_first().ok_or(FAILED)?;
        if hides_word(first) {
            // It may be a path, or a commit and paths. When it is the only word it is often a branch, which keeps
            // untracked files unless it is forced.
            let often = rest.is_empty() && overwrite.loses == Loses::Nothing;
            let from = if often { "HEAD" } else { "\0" };
            return Ok(taken(Some(from), vec![":/".to_owned()]));
        }
        let is_commit = names_shared_commit(first)
            || history.is_some_and(|history| history.made(first))
            || (!first.starts_with(':') && self.is_tree(first)?);
        if rest.is_empty() && (is_commit || !self.is_tracked(first)?) {
            return Ok(Overwrite {
                from: Some(first.clone()),
                paths: Vec::new(),
                switches: true,
                undecided: false,
                ..*overwrite
            });
        }
        // A name that is neither may come with the fetch.
        if is_commit || (fetched > Fetched::Nothing && !self.is_tracked(first)?) {
            return Ok(taken(Some(first), pathspecs(rest)));
        }
        Ok(taken(None, pathspecs(words)))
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

    /// Whether a name stands for a commit or a tree. A clone may have a commit without its tree.
    fn is_tree(&self, name: &str) -> Result<bool, Failure> {
        if self.commit(name)?.is_some() {
            return Ok(true);
        }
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

    /// The tracked files with a change that a form loses.
    fn changed(&self, paths: &[String], loses: Loses) -> Result<BTreeSet<String>, Failure> {
        let entries = self.names(&STATUS, None, paths)?;
        // Each starts with a letter for the index, a letter for the work tree and a space.
        let entries = entries.iter().filter(|entry| {
            let letter = |at| entry.as_bytes().get(at).copied().unwrap_or_default();
            match loses {
                Loses::Nothing => false,
                Loses::Unstaged => letter(1) != b' ',
                Loses::Staged => letter(0) != b' ' && !b"MT".contains(&letter(1)),
                Loses::All => true,
            }
        });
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

    /// Whether git finds no repository and none is here that it only cannot read.
    pub(super) fn is_missing(&self) -> bool {
        self.place() == Err(FAILED) && !in_the_way(&self.path().join(".git"))
    }

    /// Fails when the time for the whole command is up.
    pub(super) fn in_time(&self) -> Result<(), Failure> {
        if Instant::now() < self.git.deadline {
            Ok(())
        } else {
            Err("the command takes too long to follow")
        }
    }

    /// Git's own folder for the work tree it is in.
    pub(super) fn place(&self) -> Result<String, Failure> {
        self.git(&["rev-parse", "--absolute-git-dir"])
    }

    /// Git's own folder for the whole repository, which its worktrees share.
    pub(super) fn common(&self) -> Result<PathBuf, Failure> {
        let common = self.git(&["rev-parse", "--git-common-dir"])?;
        let common = self.path().join(common.trim_end_matches('\n'));
        common.canonicalize().map_err(|_| FAILED)
    }

    /// The folder git runs in, as the system finds it.
    fn path(&self) -> PathBuf {
        let folders = self.folder.into_iter();
        folders
            .chain(self.within.iter().map(String::as_str))
            .collect()
    }

    /// The commit that a name stands for, or nothing when there is none.
    pub(super) fn commit(&self, name: &str) -> Result<Option<String>, Failure> {
        let name = format!("{name}^{{commit}}");
        let read = [
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &name,
        ];
        match self.git(&read) {
            Ok(commit) => Ok(Some(commit.trim_end().to_owned())),
            Err(FAILED) => Ok(None),
            Err(why) => Err(why),
        }
    }

    /// The commits that these reach and the ones to keep do not, each by its short name and its subject.
    pub(super) fn commits(&self, from: &[&str], keep: &[String]) -> Result<Vec<String>, Failure> {
        let commits = self.commits_of(from, keep)?;
        Ok(commits.into_iter().map(|(_, commit)| commit).collect())
    }

    /// The same, each behind the one of these from which git came to it.
    pub(super) fn commits_of(
        &self,
        from: &[&str],
        keep: &[String],
    ) -> Result<Vec<(String, String)>, Failure> {
        self.log("--format=%S %h %s", from, keep)
    }

    /// The same, each by what the format says before its first space and after it.
    pub(super) fn log(
        &self,
        format: &str,
        from: &[&str],
        keep: &[String],
    ) -> Result<Vec<(String, String)>, Failure> {
        // To check a signature, git would run a program.
        let mut arguments = vec!["log", "--no-show-signature", "--encoding=UTF-8", format];
        arguments.extend(from);
        arguments.push("--not");
        arguments.extend(keep.iter().map(String::as_str));
        let listing = self.git(&arguments)?;
        let commits = listing.lines().filter_map(|line| line.split_once(' '));
        Ok(commits
            .map(|(from, commit)| (from.to_owned(), commit.to_owned()))
            .collect())
    }

    /// Every setting with its value, the one that counts last.
    pub(super) fn settings(&self) -> Result<Vec<(String, String)>, Failure> {
        let settings = self.git(&["config", "--list", "-z"])?;
        let settings = settings.split_terminator('\0');
        // One without a value is true.
        Ok(settings
            .map(|setting| setting.split_once('\n').unwrap_or((setting, "true")))
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect())
    }

    /// What each stash is called, the last one first.
    pub(super) fn stashes(&self) -> Result<Vec<String>, Failure> {
        // To check a signature, git would run a program.
        let listing = [
            "-c",
            "log.showSignature=false",
            "stash",
            "list",
            "--format=%gs",
        ];
        Ok(self.git(&listing)?.lines().map(str::to_owned).collect())
    }

    /// The files in a stash.
    pub(super) fn stashed(&self, number: usize) -> Result<BTreeSet<String>, Failure> {
        let stash = format!("stash@{{{number}}}");
        let listing = [
            "stash",
            "show",
            "--include-untracked",
            "--name-only",
            "--no-renames",
            "-z",
            &stash,
        ];
        let listing = self.git(&listing)?;
        Ok(listing.split_terminator('\0').map(str::to_owned).collect())
    }

    /// Whether anything is changed or new.
    pub(super) fn has_changes(&self) -> Result<bool, Failure> {
        self.names_no_filter()?;
        let status = [
            "status",
            "--porcelain",
            "--no-renames",
            "--untracked-files=normal",
            "--ignore-submodules=dirty",
        ];
        Ok(!self.git(&status)?.is_empty())
    }

    /// The worktrees of the repository, the main one first.
    pub(super) fn worktrees(&self) -> Result<Vec<Worktree>, Failure> {
        let listing = self.git(&["worktree", "list", "--porcelain"])?;
        let worktrees = listing.split("\n\n").filter_map(|lines| {
            let line = |start: &str| lines.lines().find_map(|line| line.strip_prefix(start));
            let commit = line("HEAD ").filter(|_| line("detached").is_some());
            Some(Worktree {
                path: line("worktree ")?.to_owned(),
                detached: commit.map(str::to_owned),
            })
        });
        Ok(worktrees.collect())
    }

    /// The worktree that git removes by this name: the end of its path when that is enough, or a path. It never removes
    /// the main one.
    pub(super) fn worktree<'a>(
        &self,
        worktrees: &'a [Worktree],
        name: &str,
    ) -> Option<&'a Worktree> {
        let name = name.trim_end_matches('/');
        let ends = |worktree: &&Worktree| {
            let path = worktree.path.to_lowercase();
            let rest = path.strip_suffix(&name.to_lowercase());
            rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
        };
        let mut ending = worktrees.iter().filter(ends);
        let found = match (ending.next(), ending.next()) {
            (Some(worktree), None) => worktree,
            _ => {
                // The folder itself may be gone.
                let real = |path: &Path| {
                    let above =
                        || Some(path.parent()?.canonicalize().ok()?.join(path.file_name()?));
                    path.canonicalize().ok().or_else(above)
                };
                let path = real(&self.path().join(name))?;
                worktrees
                    .iter()
                    .find(|worktree| real(Path::new(&worktree.path)).as_ref() == Some(&path))?
            }
        };
        (found.path != worktrees.first()?.path).then_some(found)
    }

    /// The files that git deletes with this worktree. Without force it stops at any that it lists, but not at one it
    /// ignores.
    pub(super) fn held(&self, forced: bool, changed: bool) -> Result<Option<Loss>, Failure> {
        self.names_no_filter()?;
        if !self.submodules(&[])?.is_empty() {
            return if forced { Err(IN_SUBMODULE) } else { Ok(None) };
        }
        let status = [
            "status",
            "--porcelain",
            "--no-renames",
            "--ignore-submodules=dirty",
        ];
        // A setting may keep untracked files from this list, and git then deletes them.
        let stops = !forced && !self.git(&status)?.is_empty();
        if stops && !changed {
            return Ok(None);
        }
        let all = [
            &status[..],
            &["-z", "--untracked-files=normal", "--ignored"],
        ]
        .concat();
        let mut work = Work::default();
        for entry in self.git(&all)?.split_terminator('\0') {
            let Some((kind, name)) = entry.split_at_checked(3) else {
                continue;
            };
            let names = match kind {
                "!! " => &mut work.ignored,
                _ if stops => continue,
                "?? " => &mut work.untracked,
                _ => &mut work.changed,
            };
            names.insert(name.to_owned());
        }
        Ok((!work.is_empty()).then(|| Loss {
            what: format!("destroy {}", work.describe()),
            unsure: stops.then_some("an earlier part of the command may change what git stops at"),
        }))
    }

    /// What is under way in the work tree with this folder of git's own.
    pub(super) fn operation(place: &str) -> Option<&'static str> {
        let place = Path::new(place.trim_end_matches('\n'));
        let operations = [
            ("rebase-merge", "rebase"),
            ("rebase-apply", "rebase"),
            ("MERGE_HEAD", "merge"),
            ("CHERRY_PICK_HEAD", "cherry-pick"),
            ("REVERT_HEAD", "revert"),
            ("BISECT_LOG", "bisect"),
        ];
        let mut operations = operations.into_iter();
        operations.find_map(|(file, name)| place.join(file).exists().then_some(name))
    }

    /// The full names of the branches that a rebase under way in that work tree moves, each with the commit it goes on
    /// top of.
    pub(super) fn rebasing(place: &str) -> Vec<(String, String)> {
        let place = Path::new(place.trim_end_matches('\n'));
        let read = |folder: &str, name: &str| {
            let mut text = String::new();
            let file = std::fs::File::open(place.join(folder).join(name)).ok()?;
            file.take(LARGEST_LISTING).read_to_string(&mut text).ok()?;
            Some(text.trim_end().to_owned())
        };
        let mut moves = Vec::new();
        for folder in ["rebase-merge", "rebase-apply"] {
            let Some(onto) = read(folder, "onto") else {
                continue;
            };
            // The one it is for, and those it takes along. Beside the names, there are commits, and a text for no branch.
            let names = ["head-name", "update-refs"].map(|name| read(folder, name));
            let lines = names.iter().flatten().flat_map(|names| names.lines());
            let names = lines.filter(|line| line.starts_with("refs/heads/"));
            moves.extend(names.map(|name| (name.to_owned(), onto.clone())));
        }
        moves
    }

    /// Whether a setting is on, when there is one of this name.
    pub(super) fn is_set(&self, name: &str) -> Result<Option<bool>, Failure> {
        let settings = self.settings()?;
        let set = settings.iter().rev().find(|(set, _)| set == name);
        Ok(set.map(|(_, value)| !is_no(value)))
    }

    /// What a git command prints. A listing longer than the guard reads is a failure, because what is cut off may matter.
    pub(super) fn git(&self, arguments: &[&str]) -> Result<String, Failure> {
        let answer = self.search(arguments);
        answer.map_err(|why| if why == NO_MATCH { FAILED } else { why })
    }

    /// The same for a command that may find nothing, which is then a failure of its own.
    fn search(&self, arguments: &[&str]) -> Result<String, Failure> {
        let folders = self.folder.into_iter();
        let folders = folders.chain(self.within.iter().map(String::as_str));
        // An empty word stands between the two.
        let call = folders.chain([""]).chain(arguments.iter().copied());
        let call: Vec<String> = call.map(str::to_owned).collect();
        if let Some(answer) = self.git.answers.borrow().get(&call) {
            return answer.clone();
        }
        let answer = self.read(arguments, |stdout| {
            let mut listing = Vec::new();
            stdout.take(LARGEST_LISTING).read_to_end(&mut listing)?;
            Ok(((listing.len() as u64) < LARGEST_LISTING).then_some(listing))
        });
        self.git.answers.borrow_mut().insert(call, answer.clone());
        answer
    }

    /// Runs git, and gives what `listing` keeps of its output, which is nothing when there is more than it reads.
    fn read(
        &self,
        arguments: &[&str],
        listing: fn(ChildStdout) -> std::io::Result<Option<Vec<u8>>>,
    ) -> Result<String, Failure> {
        if arguments != SETTINGS && arguments != STAYS && self.partial()? {
            self.git(&STAYS).map_err(|why| instead(why, LEFT))?;
        }
        let left = self.git.deadline.saturating_duration_since(Instant::now());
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
            // Read in one language, write no index content, fetch nothing. The check above sees that git knows the last one.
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
            Some(_) if status.code() == Some(1) => Err(NO_MATCH),
            Some(_) => Err(FAILED),
        }
    }
}

/// Whether a name such as `main...topic` stands for the commit that two branches share, which `rev-parse` cannot verify.
fn names_shared_commit(name: &str) -> bool {
    name.contains("...")
}

/// Those that are not in `known`, by themselves or with their whole folder.
fn beside(names: BTreeSet<String>, known: &BTreeSet<String>) -> BTreeSet<String> {
    let folders: Vec<_> = known.iter().filter(|name| name.ends_with('/')).collect();
    let is_known = |name: &String| {
        known.contains(name)
            || folders
                .iter()
                .any(|folder| name.starts_with(folder.as_str()))
    };
    names.into_iter().filter(|name| !is_known(name)).collect()
}

/// A line of a `.gitignore` as the option of `git clean` that means the same.
fn exclusion(file: &str, line: &str) -> Option<String> {
    let folder = file.strip_suffix(".gitignore")?;
    // An editor may put a mark before the first line.
    let line = line.trim_start_matches('\u{feff}');
    let kept = line.trim_end_matches(' ');
    // A backslash keeps the space behind it.
    let kept = if kept.ends_with('\\') {
        line.get(..=kept.len()).unwrap_or(kept)
    } else {
        kept
    };
    if kept.is_empty() || kept.starts_with('#') {
        return None;
    }
    if folder.is_empty() {
        return Some(format!("--exclude={kept}"));
    }
    let (not, rule) = match kept.strip_prefix('!') {
        Some(rule) => ("!", rule),
        None => ("", kept),
    };
    let mut place = String::new();
    for letter in folder.chars() {
        if ['\\', '*', '?', '['].contains(&letter) {
            place.push('\\');
        }
        place.push(letter);
    }
    // Without a slash inside, it counts at any depth.
    let depth = if rule.strip_suffix('/').unwrap_or(rule).contains('/') {
        ""
    } else {
        "**/"
    };
    let rule = rule.strip_prefix('/').unwrap_or(rule);
    Some(format!("--exclude={not}/{place}{depth}{rule}"))
}

/// What the question says about these files, of which the last may be lost.
fn losses(work: Work, doubtful: Work, why: Failure) -> Vec<Loss> {
    [(work, None), (doubtful, Some(why))]
        .into_iter()
        .filter(|(work, _)| !work.is_empty())
        .map(|(work, unsure)| Loss {
            what: format!("destroy {}", work.describe()),
            unsure,
        })
        .collect()
}

/// Gives a failure that says only that git failed the words that fit where it did.
pub(super) fn instead(why: Failure, words: Failure) -> Failure {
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
