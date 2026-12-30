//! Reads what a listed form would destroy in the repository it runs in.

use std::collections::BTreeSet;
use std::io::{BufRead, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::time::Instant;

use super::forms::{Destroys, hides_word, pathspecs};
use super::{Fetched, Listed};
use crate::shell::UNKNOWN;

/// Enough to name what would be lost; the rest is only counted.
const LARGEST_LISTING: u64 = 1 << 20;
/// The index is read whole and hardly any of it is kept.
const LARGEST_INDEX: u64 = 64 << 20;
const NAMES_SHOWN: usize = 5;
const LONGEST_NAME: usize = 100;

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
}

impl Work {
    pub(super) fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.untracked.is_empty()
    }

    pub(super) fn describe(&self) -> String {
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

pub(super) struct Repository<'a> {
    pub(super) folder: Option<&'a str>,
    /// The folders git goes to from there, resolved by git as it does for the command.
    pub(super) within: &'a [String],
    pub(super) deadline: Instant,
}

/// Why git gave no answer. The guard then asks, and gives the reason.
type Failure = &'static str;
const FAILED: Failure = "git cannot read this repository";
const SLOW: Failure = "git did not answer in time";

impl Repository<'_> {
    /// What a listed form would destroy, and what it may if a commit that is not here yet has a file in its place.
    pub(super) fn at_risk(&self, listed: &Listed) -> Result<(Work, Work), Failure> {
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
    pub(super) fn switches(&self, listed: &Listed) -> bool {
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
