//! Holds the guard to `docs/guard-list.md`. Every repository here is made for one test, in a temporary folder.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// A temporary folder, removed at the end.
pub(super) struct Folder(pub(super) PathBuf);

impl Folder {
    pub(super) fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("bonsai test {}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn piped() -> (Stdio, Stdio) {
    (Stdio::piped(), Stdio::piped())
}

/// Keeps git to the throwaway repository, whatever the environment of the test says.
fn isolated(command: &mut Command) -> &mut Command {
    command
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        // A folder with no repository stays so when the temporary folder is inside one.
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
}

pub(super) fn git(folder: &Path, arguments: &str) -> String {
    let mut git = Command::new("git");
    git.args([
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
    ])
    .args(arguments.split(' '))
    .current_dir(folder);
    let output = super::run(isolated(&mut git), piped);
    assert!(output.status.success(), "git {arguments}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// Puts a new repository in a folder into a state of the list, and gives the folder the command runs in.
fn repository(folder: &Path, state: &str) -> PathBuf {
    let write = |name: &str, text: &str| fs::write(folder.join(name), text).unwrap();
    if state == "no commit" {
        git(folder, "init -q -b main");
        write("a.txt", "work\n");
        return folder.to_owned();
    }
    if state == "outside" {
        // The same, because outside a repository `git diff` compares two files.
        write("a.txt", "work\n");
        write("b.txt", "work\n");
        return folder.to_owned();
    }
    git(folder, "init -q -b main");
    fs::create_dir(folder.join("sub")).unwrap();
    for name in ["a.txt", "b.txt", "sub/c.txt"] {
        write(name, "committed\n");
    }
    write(".gitignore", "*.log\n");
    git(folder, "add .");
    git(folder, "commit -q -m first");
    git(folder, "checkout -q -b other");
    write("new.txt", "of the other branch\n");
    git(folder, "add .");
    git(folder, "commit -q -m second");
    git(folder, "checkout -q main");

    let (state, inside) = match state.split_once(", in ") {
        Some((state, inside)) => (state, folder.join(inside)),
        None => (state, folder.to_owned()),
    };
    match state {
        "clean" => {}
        "partial clone" => {
            git(folder, "config remote.origin.promisor true");
        }
        "unstaged" => write("a.txt", "work\n"),
        "staged" => {
            write("a.txt", "work\n");
            git(folder, "add a.txt");
        }
        "staged only" => {
            write("a.txt", "work\n");
            git(folder, "add a.txt");
            write("a.txt", "committed\n");
        }
        "deleted" => fs::remove_file(folder.join("a.txt")).unwrap(),
        "staged and deleted" => {
            write("a.txt", "work\n");
            git(folder, "add a.txt");
            fs::remove_file(folder.join("a.txt")).unwrap();
        }
        "staged and changed again" => {
            write("a.txt", "staged\n");
            git(folder, "add a.txt");
            write("a.txt", "work\n");
        }
        "conflict" => {
            git(folder, "checkout -q -b theirs");
            write("a.txt", "theirs\n");
            git(folder, "commit -q -a -m theirs");
            git(folder, "checkout -q main");
            write("a.txt", "ours\n");
            git(folder, "commit -q -a -m ours");
            // It succeeds, where `git merge` stops at the conflict.
            git(folder, "read-tree -m -u --aggressive main~1 main theirs");
            write("a.txt", "work\n");
        }
        "no longer tracked" => {
            git(folder, "rm -q --cached a.txt");
            write("a.txt", "work\n");
        }
        "new file staged only" => {
            write("draft.txt", "work\n");
            git(folder, "add draft.txt");
            fs::remove_file(folder.join("draft.txt")).unwrap();
        }
        "new file staged" => {
            write("draft.txt", "work\n");
            git(folder, "add draft.txt");
        }
        "untracked" => write("new.txt", "work\n"),
        "untracked in a clone" => {
            write("new.txt", "work\n");
            leave_to_remote(folder, "other");
        }
        "unrelated untracked" => write("notes.txt", "work\n"),
        "untracked and not shown" => {
            git(folder, "config status.showUntrackedFiles no");
            write("new.txt", "work\n");
        }
        "clone" | "clone with notes" => {
            git(folder, "remote add origin .");
            git(folder, "update-ref refs/remotes/origin/main HEAD");
            git(folder, "branch -q -u origin/main");
            if state == "clone with notes" {
                write("notes.txt", "work\n");
            }
        }
        "submodule"
        | "recursing submodule"
        | "staged submodule"
        | "moved submodule"
        | "deep submodule"
        | "magic submodule"
        | "empty submodule" => submodule(folder, state),
        "submodule in a clone" => {
            submodule(folder, state);
            leave_to_remote(folder, "file");
        }
        "tagged submodule" => {
            submodule(folder, state);
            git(folder, "tag file main");
        }
        "branches" => branches(folder),
        "detached" => {
            git(folder, "checkout -q --detach");
            commit(folder, "topic");
        }
        "pushed" | "pushed and ahead" | "rewritten" | "behind" | "behind and merged"
        | "overtaken" => {
            pushed(folder, state);
        }
        "behind and rebasing" => {
            pushed(folder, "behind");
            git(folder, "config pull.rebase true");
        }
        "put back" | "put back and pushed" => {
            commit(folder, "one");
            commit(folder, "two");
            git(folder, "checkout -q -b topic --track main");
            commit(folder, "three");
            git(folder, "branch -q -f main main~2");
            if state == "put back and pushed" {
                remote(folder, &["main", "topic"]);
                git(folder, "branch -q -u main");
            }
        }
        "local stack" => {
            git(folder, "checkout -q -b part --track main");
            commit(folder, "first");
            git(folder, "checkout -q -b topic --track part");
            commit(folder, "second");
            git(folder, "checkout -q main");
            commit(folder, "ahead");
            git(folder, "checkout -q topic");
        }
        "stacked" | "stacked and updating" => {
            git(folder, "checkout -q -b part");
            commit(folder, "first");
            git(folder, "checkout -q -b topic");
            commit(folder, "second");
            remote(folder, &["main", "part"]);
            git(folder, "checkout -q main");
            commit(folder, "later");
            git(folder, "push -q");
            git(folder, "checkout -q topic");
            if state == "stacked and updating" {
                git(folder, "config rebase.updateRefs true");
            }
        }
        "stopped rebase" => {
            pushed(folder, "behind");
            commit(folder, "second");
            git(folder, "branch copy");
            // The second time, there is such a folder.
            stop_rebase(folder, "mkdir .git/stopped");
        }
        "pushed to a fork" | "branch pushed to a fork" => {
            pushed(folder, "pushed");
            git(folder, "init -q --bare .git/fork.git");
            git(folder, "remote add fork ./.git/fork.git");
            git(folder, "checkout -q --detach");
            commit(folder, "theirs");
            git(folder, "push -q fork HEAD:refs/heads/topic");
            git(folder, "checkout -q topic");
            let setting = if state == "pushed to a fork" {
                "remote.pushDefault"
            } else {
                "branch.topic.pushRemote"
            };
            git(folder, &format!("config {setting} fork"));
        }
        "worktrees" => worktrees(folder),
        "one worktree" => {
            write(".git/info/exclude", "/wt/\n");
            git(folder, "worktree add -q wt/both");
            write("wt/both/a.txt", "work\n");
        }
        "untracked folder" => {
            fs::create_dir(folder.join("fresh")).unwrap();
            write("fresh/d.txt", "work\n");
        }
        "ignored" => write("x.log", "work\n"),
        "ignored in the way" | "gone again" => {
            git(folder, "checkout -q -b logs");
            write("x.log", "of the branch\n");
            if state == "gone again" {
                write("notes.txt", "of the branch\n");
            }
            git(folder, "add -f .");
            git(folder, "commit -q -m logs");
            if state == "gone again" {
                git(folder, "rm -q x.log notes.txt");
                git(folder, "commit -q -m gone");
            }
            git(folder, "checkout -q main");
            write("x.log", "work\n");
            if state == "gone again" {
                write("notes.txt", "work\n");
            }
        }
        "other rules" | "clone with other rules" => {
            git(folder, "checkout -q -b bare");
            git(folder, "rm -q .gitignore");
            git(folder, "commit -q -m bare");
            git(folder, "checkout -q -b more main");
            write(".gitignore", "*.log\n*.tmp\n");
            git(folder, "commit -q -a -m more");
            git(folder, "checkout -q main");
            write("x.log", "work\n");
            if state == "clone with other rules" {
                remote(folder, &["main", "bare", "more"]);
                git(folder, "branch -q -u origin/bare more");
                git(folder, "branch -q -D bare");
            }
        }
        "shared folder" => {
            git(folder, "checkout -q -b app");
            fs::create_dir(folder.join("pkg")).unwrap();
            write("pkg/index.txt", "of the branch\n");
            git(folder, "add .");
            git(folder, "commit -q -m app");
            git(folder, "checkout -q main");
            fs::create_dir(folder.join("pkg")).unwrap();
            write("pkg/notes.txt", "work\n");
            remote(folder, &["main", "app"]);
        }
        "stash" | "stash and a change" => {
            write("a.txt", "work\n");
            git(folder, "stash -q");
            if state == "stash and a change" {
                write("b.txt", "work\n");
            }
        }
        "broken" => write(".git/HEAD", "nothing git knows\n"),
        "long listing" => {
            // Longer than the guard reads, with the file that matters at its end.
            let blob = git(folder, "rev-parse HEAD:a.txt");
            let entry = |name: &str| format!("100644 blob {}\t{name}\n", blob.trim());
            let mut tree: String = (0..6_000)
                .map(|number| entry(&format!("n{number:0>184}")))
                .collect();
            tree += &entry("scratch");
            branch(folder, "many", tree.as_bytes());
            write("scratch", "work\n");
        }
        "name not in UTF-8" => {
            let blob = git(folder, "rev-parse HEAD:a.txt");
            let entry = format!("100644 blob {}\t", blob.trim());
            branch(folder, "latin", &[entry.as_bytes(), b"caf\xe9\n"].concat());
        }
        "skipped file" => {
            git(folder, "update-index --skip-worktree a.txt");
            write("a.txt", "work\n");
        }
        "magic name" => {
            write(":b.txt", "committed\n");
            git(folder, "add .");
            git(folder, "commit -q -m third");
            write(":b.txt", "work\n");
        }
        "nested repository" | "linked folder" => {
            let nested = folder.join("subrepo");
            fs::create_dir(&nested).unwrap();
            git(&nested, "init -q -b trunk");
            write("subrepo/main", "committed\n");
            git(&nested, "add .");
            git(&nested, "commit -q -m first");
            write("subrepo/main", "work\n");
            if state == "linked folder" {
                fs::create_dir(nested.join("deep")).unwrap();
                std::os::unix::fs::symlink("subrepo/deep", folder.join("link")).unwrap();
            }
        }
        "excluded by a setting" | "excluded in the repository" => {
            git(folder, "checkout -q -b bare");
            git(folder, "rm -q .gitignore");
            git(folder, "commit -q -m bare");
            git(folder, "checkout -q -b back main");
            write(".gitignore", "*.log\n!kept.txt\n");
            git(folder, "commit -q -a -m back");
            git(folder, "checkout -q main");
            fs::create_dir_all(folder.join(".git/info")).unwrap();
            write(".git/info/exclude", "kept.txt\n");
            if state == "excluded by a setting" {
                fs::rename(
                    folder.join(".git/info/exclude"),
                    folder.join(".git/excluded"),
                )
                .unwrap();
                git(folder, "config core.excludesFile .git/excluded");
            }
            write("kept.txt", "work\n");
        }
        "own filter" => {
            git(folder, "config filter.own.clean cat");
        }
        _ => panic!("the list names a state no test makes: {state}"),
    }
    inside
}

/// Makes a branch with one commit on top of `HEAD`, whose tree holds what `git mktree` reads.
fn branch(folder: &Path, name: &str, tree: &[u8]) {
    let file = folder.join("tree");
    fs::write(&file, tree).unwrap();
    let mut mktree = Command::new("git");
    mktree
        .arg("mktree")
        .current_dir(folder)
        .stdin(fs::File::open(&file).unwrap());
    let tree = super::run(isolated(&mut mktree), piped).stdout;
    fs::remove_file(file).unwrap();
    let tree = String::from_utf8(tree).unwrap();
    let commit = format!("commit-tree -p HEAD -m {name} {}", tree.trim());
    let commit = git(folder, &commit);
    git(folder, &format!("branch {name} {}", commit.trim()));
}

/// Commits a new file, named like the commit.
fn commit(folder: &Path, name: &str) {
    fs::write(folder.join(format!("{name}.txt")), format!("{name}\n")).unwrap();
    git(folder, &format!("add {name}.txt"));
    git(folder, &format!("commit -q -m {name}"));
}

/// Gives a repository a remote of its own, which no other folder has, and pushes these branches to it.
fn remote(folder: &Path, branches: &[&str]) {
    git(folder, "init -q --bare .git/remote.git");
    git(folder, "remote add origin ./.git/remote.git");
    git(folder, &format!("push -q -u origin {}", branches.join(" ")));
}

/// Makes branches that hold a commit of their own, and others that hold it too.
fn branches(folder: &Path) {
    for (name, start) in [
        ("topic", "main"),
        ("twin", "main"),
        ("tagged", "main"),
        ("shared", "main"),
    ] {
        git(folder, &format!("checkout -q -b {name} {start}"));
        commit(folder, name);
    }
    git(folder, "checkout -q main");
    git(folder, "branch merged");
    git(folder, "branch twin-too twin");
    git(folder, "tag v1 tagged");
    remote(folder, &["main", "shared"]);
    // Somebody has deleted it there since.
    git(folder, "--git-dir .git/remote.git branch -q -D shared");
}

/// Puts a repository on the branch `topic`, whose first commit a remote has.
fn pushed(folder: &Path, state: &str) {
    git(folder, "checkout -q -b topic");
    commit(folder, "first");
    remote(folder, &["main", "topic"]);
    if state == "pushed and ahead" {
        commit(folder, "second");
    }
    if state == "rewritten" {
        git(folder, "commit -q --amend -m again");
    }
    if state.starts_with("behind") {
        git(folder, "checkout -q main");
        commit(folder, "later");
        git(folder, "push -q");
        git(folder, "checkout -q topic");
    }
    if state == "behind and merged" {
        git(folder, "merge -q --no-edit main");
    }
    if state == "overtaken" {
        git(folder, "checkout -q --detach");
        commit(folder, "unseen");
        // A push would tell this clone, from git 2.56 on also one to the address.
        git(folder, "--git-dir .git/remote.git fetch -q . HEAD:topic");
        git(folder, "checkout -q topic");
    }
}

/// Adds a worktree for each thing that one may hold.
fn worktrees(folder: &Path) {
    let write = |name: &str| {
        let file = folder.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, name).unwrap();
    };
    write(".git/info/exclude");
    fs::write(folder.join(".git/info/exclude"), "/wt/\nnode_modules/\n").unwrap();
    fs::write(folder.join("a.txt"), "work\n").unwrap();
    git(folder, "stash -q");
    for name in ["clean", "changed", "new", "ignored", "both", "rebasing"] {
        git(folder, &format!("worktree add -q -b {name} wt/{name}"));
    }
    for name in ["detached", "gone", "looking"] {
        git(folder, &format!("worktree add -q --detach wt/{name}"));
        if name != "looking" {
            commit(&folder.join("wt").join(name), name);
        }
    }
    fs::remove_dir_all(folder.join("wt/gone")).unwrap();
    write("wt/changed/a.txt");
    write("wt/new/new.txt");
    write("wt/ignored/node_modules/x/y.js");
    write("wt/ignored/x.log");
    write("wt/both/a.txt");
    write("wt/both/x.log");
    let rebasing = folder.join("wt/rebasing");
    commit(&rebasing, "one");
    commit(&rebasing, "two");
    stop_rebase(&rebasing, "false");
    assert!(folder.join(".git/worktrees/rebasing/rebase-merge").exists());
}

/// Starts a rebase that stops when this command fails after a commit, which git reports as a failure.
fn stop_rebase(folder: &Path, command: &str) {
    let mut rebase = Command::new("git");
    rebase
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(["rebase", "-q", "--exec", command, "main"])
        .current_dir(folder);
    super::run(isolated(&mut rebase), piped);
}

/// Leaves a branch only as one of a remote.
fn leave_to_remote(folder: &Path, name: &str) {
    git(folder, "remote add origin .");
    git(
        folder,
        &format!("update-ref refs/remotes/origin/{name} {name}"),
    );
    git(folder, &format!("branch -q -D {name}"));
}

/// Gives a repository a submodule `lib` with a change in it, and branches that put something else in its place.
fn submodule(folder: &Path, state: &str) {
    let write = |name: &str, text: &str| fs::write(folder.join(name), text).unwrap();
    let (place, instead) = match state {
        "deep submodule" => ("vendor/lib", "vendor"),
        "magic submodule" => (":lib", ":lib"),
        _ => ("lib", "lib"),
    };
    let lib = folder.join(place);
    let file = lib.join("l.txt");
    git(folder, "checkout -q -b file");
    write(instead, "a file\n");
    git(folder, "add .");
    git(folder, "commit -q -m file");
    git(folder, "checkout -q -b folder main");
    fs::create_dir_all(&lib).unwrap();
    fs::write(&file, "of a folder\n").unwrap();
    git(folder, "add .");
    git(folder, "commit -q -m folder");
    git(folder, "checkout -q main");

    fs::create_dir_all(&lib).unwrap();
    git(&lib, "init -q");
    fs::write(&file, "committed\n").unwrap();
    git(&lib, "add .");
    git(&lib, "commit -q -m first");
    let config = "config -f .gitmodules submodule.lib";
    git(folder, &format!("{config}.path {place}"));
    git(folder, &format!("{config}.url ./lib"));
    git(folder, "-c advice.addEmbeddedRepo=false add .");
    // `git submodule` reads such a path as a pattern.
    if state != "magic submodule" {
        git(folder, "submodule -q init");
        git(folder, "submodule --quiet absorbgitdirs");
    }
    if state != "staged submodule" {
        git(folder, "commit -q -m third");
    }
    // `other` has the submodule too, in another commit.
    let later = git(folder, "commit-tree -p HEAD -m later HEAD^{tree}");
    git(folder, &format!("branch -q -f other {}", later.trim()));
    if state == "empty submodule" {
        git(folder, "submodule --quiet deinit -f lib");
        return;
    }
    if state == "recursing submodule" {
        git(folder, "config submodule.recurse true");
    }
    fs::write(&file, "work\n").unwrap();
    if state == "moved submodule" {
        git(&lib, "commit -q -a -m second");
    }
}

/// Runs the guard on a hook's input, from a file so that nothing waits on a pipe.
fn guard_on(input: &str, change: impl FnOnce(&mut Command)) -> Output {
    static INPUTS: AtomicUsize = AtomicUsize::new(0);
    let number = INPUTS.fetch_add(1, Ordering::Relaxed);
    let name = format!("bonsai-{}-{number}.input", std::process::id());
    let file = std::env::temp_dir().join(name);
    fs::write(&file, input).unwrap();
    let mut engine = super::engine(&["guard"]);
    isolated(&mut engine).stdin(fs::File::open(&file).unwrap());
    change(&mut engine);
    let output = super::run(&mut engine, piped);
    fs::remove_file(file).unwrap();
    output
}

/// The input Claude Code gives a hook that runs before a shell command.
fn input(command: &str, folder: &Path, subagent: bool) -> Value {
    let mut input = json!({
        "session_id": "abc123",
        "cwd": folder.to_str().unwrap(),
        "permission_mode": "default",
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": {"command": command, "description": "A test"},
        // A session started with `--agent` has this field and is no subagent.
        "agent_type": "general-purpose",
    });
    if subagent {
        input["agent_id"] = json!("agent-abc123");
    }
    input
}

/// The decision and the reason in a hook's output, or nothing.
fn answer(output: &Output) -> Option<(String, String)> {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    if output.stdout.is_empty() {
        return None;
    }
    let output: Value = serde_json::from_slice(&output.stdout).unwrap();
    let output = output["hookSpecificOutput"].as_object().unwrap();
    assert_eq!(output["hookEventName"], "PreToolUse");
    let text = |name: &str| output[name].as_str().unwrap().to_owned();
    Some((text("permissionDecision"), text("permissionDecisionReason")))
}

fn ask(folder: &Path, command: &str) -> Option<(String, String)> {
    let input = input(command, folder, false).to_string();
    answer(&guard_on(&input, |_| {}))
}

/// One row of the list.
struct Row {
    text: &'static str,
    command: String,
    state: &'static str,
    subagent: bool,
    expected: &'static str,
}

impl Row {
    fn new(text: &'static str) -> Self {
        let cells = text.strip_suffix(" |").unwrap().rsplitn(4, " | ");
        let [expected, by, state, command] = cells.collect::<Vec<_>>().try_into().unwrap();
        let command = command.strip_prefix("| ").unwrap();
        // A command that holds a backquote stands between two of them and spaces.
        let command = match command.strip_prefix("``") {
            Some(command) => command.strip_suffix(" ``").unwrap(),
            None => command.trim_matches('`'),
        };
        let command = command.replace("\\|", "|");
        Self {
            text,
            command: command.replace('⏎', "\n").replace('␍', "\r"),
            state,
            subagent: match by {
                "main" => false,
                "subagent" => true,
                _ => panic!("nobody the guard knows: {by}"),
            },
            expected,
        }
    }

    /// Runs the guard on it in the folder of its state, and says what is wrong with the answer.
    fn check(&self, inside: &Path) -> Option<String> {
        let input = input(&self.command, inside, self.subagent).to_string();
        let answer = answer(&guard_on(&input, |_| {}));
        let given = answer.as_ref().map_or("nothing", |(decision, _)| decision);
        (given != self.expected)
            .then(|| format!("{}\n    the guard answered {answer:?}", self.text))
    }
}

/// A repository in a state of the list. The guard only reads, so every row about the state shares it.
struct State {
    name: &'static str,
    folder: Folder,
    inside: PathBuf,
    before: String,
}

impl State {
    fn new(name: &'static str) -> Self {
        let folder = Folder::new(&name.replace('/', "-"));
        let inside = repository(&folder.0, name);
        let before = Self::status(name, &folder.0);
        Self {
            name,
            folder,
            inside,
            before,
        }
    }

    fn status(name: &str, folder: &Path) -> String {
        match name {
            "outside" | "broken" => String::new(),
            _ => git(folder, "status --porcelain --ignored") + &git(folder, "stash list"),
        }
    }
}

/// Does the same to every item, eight at a time.
fn on_each<Item: Sync, Result: Send>(
    items: &[Item],
    work: impl Fn(&Item) -> Result + Sync,
) -> Vec<Result> {
    let next = AtomicUsize::new(0);
    let take = || items.get(next.fetch_add(1, Ordering::Relaxed));
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| std::iter::from_fn(take).map(&work).collect::<Vec<_>>()))
            .collect();
        let results = threads
            .into_iter()
            .flat_map(|thread| thread.join().unwrap());
        results.collect()
    })
}

#[test]
fn every_command_on_the_list_gets_its_answer() {
    let (_, table) = include_str!("../../../docs/guard-list.md")
        .split_once("| Command | State | Run by | Answer |\n")
        .unwrap();
    let rows: Vec<_> = table.lines().skip(1).map(Row::new).collect();
    // Changes with the table, so that no row is lost unseen.
    assert_eq!(rows.len(), 2142);
    let names: BTreeSet<_> = rows.iter().map(|row| row.state).collect();
    let states = on_each(&Vec::from_iter(names), |name| State::new(name));
    let places: BTreeMap<_, _> = states
        .iter()
        .map(|state| (state.name, state.inside.as_path()))
        .collect();
    let wrong = on_each(&rows, |row| row.check(places[row.state]));
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for State {
        name,
        folder,
        before,
        ..
    } in &states
    {
        let after = State::status(name, &folder.0);
        assert_eq!(&after, before, "the guard changed something: {name}");
    }
}

#[test]
fn a_rebase_before_the_form_moves_its_branch() {
    let folder = Folder::new("pull settings");
    repository(&folder.0, "behind");
    let asks = |command: &str| ask(&folder.0, command).is_some();
    let push = "git pull origin main && git push --force-with-lease";
    for (setting, expected) in [
        ("branch.topic.rebase merges", true),
        ("pull.rebase false", true),
        ("branch.topic.rebase False", false),
        ("pull.rebase true", false),
        ("branch.main.rebase true", false),
    ] {
        git(&folder.0, &format!("config {setting}"));
        assert_eq!(asks(push), expected, "{setting}");
    }

    let folder = Folder::new("stopped rebase by apply");
    repository(&folder.0, "stopped rebase");
    let own = folder.0.join(".git");
    // Where `git rebase --apply` keeps it.
    fs::rename(own.join("rebase-merge"), own.join("rebase-apply")).unwrap();
    assert!(ask(&folder.0, "git rebase --continue && git branch -D copy").is_some());

    let folder = Folder::new("stack with a main that is ahead");
    repository(&folder.0, "stacked");
    git(&folder.0, "update-ref refs/remotes/origin/main main~1");
    let push = "git push --force-with-lease origin part";
    // The pull may leave the stack alone, and then the rebase moves it.
    let pull = "git pull --rebase origin main && git rebase --update-refs main";
    assert!(ask(&folder.0, &format!("{pull} && {push}")).is_some());

    git(&folder.0, "branch -q -D part");
    // The branch is only the remote's until the command switches to it.
    let made = "git switch part && git switch topic && git rebase --update-refs main";
    assert!(ask(&folder.0, &format!("{made} && {push}")).is_some());

    let folder = Folder::new("stopped rebase of a stack");
    repository(&folder.0, "stacked and updating");
    stop_rebase(&folder.0, "mkdir .git/stopped");
    assert!(ask(&folder.0, push).is_none());
    assert!(ask(&folder.0, &format!("git rebase --continue && {push}")).is_some());

    // Nothing else has the commit of this branch, if git leaves it where it is.
    git(&folder.0, "rebase --abort");
    git(&folder.0, "update-ref -d refs/remotes/origin/part");
    assert!(ask(&folder.0, "git rebase main && git branch -D part").is_some());
    git(&folder.0, "switch -q --detach");
    fs::remove_dir(folder.0.join(".git/stopped")).unwrap();
    stop_rebase(&folder.0, "mkdir .git/stopped");
    assert!(
        ask(
            &folder.0,
            "git rebase --continue && git switch main && git branch -D topic"
        )
        .is_some()
    );

    let folder = Folder::new("rebase onto the branch it follows");
    repository(&folder.0, "branches");
    git(&folder.0, "branch -q -u topic twin");
    for (rebase, expected) in [
        ("git rebase", false),
        ("git rebase --keep-base", true),
        ("git rebase -i --autosquash", false),
        ("git rebase -i --autosquash --keep-base", true),
    ] {
        let command = format!("git switch twin && {rebase} && git branch -D topic");
        assert_eq!(ask(&folder.0, &command).is_some(), expected, "{rebase}");
    }
    git(&folder.0, "switch -q --orphan alone");
    commit(&folder.0, "alone");
    let command = "git rebase --keep-base main; git branch -D alone";
    let (_, question) = ask(&folder.0, command).unwrap();
    assert!(question.contains("share no commit"), "{question}");

    let folder = Folder::new("stopped rebase of no branch");
    repository(&folder.0, "detached");
    git(&folder.0, "branch -f main other");
    git(&folder.0, "branch -q -D other");
    stop_rebase(&folder.0, "false");
    // It leaves no branch that has the commit of `main` too.
    assert!(ask(&folder.0, "git rebase --continue && git branch -D main").is_some());
}

#[test]
fn a_rebase_goes_by_where_its_upstream_stood() {
    let folder = Folder::new("fork point");
    repository(&folder.0, "put back");
    let asks = |command: &str| ask(&folder.0, command).is_some();
    for (setting, expected) in [("false", false), ("true", true)] {
        git(&folder.0, &format!("config rebase.forkPoint {setting}"));
        assert_eq!(asks("git rebase"), expected, "{setting}");
        assert!(asks("git rebase --fork-point main"), "{setting}");
        assert!(!asks("git rebase main"), "{setting}");
    }
    // Git leaves this one where it is, and so it keeps them.
    git(&folder.0, "branch -q below topic~1");
    assert!(!asks("git rebase --update-refs"));
    git(&folder.0, "branch -q -D below");
    git(&folder.0, "reflog expire --expire=all refs/heads/main");
    assert!(!asks("git rebase"));

    let folder = Folder::new("fork point of a remote");
    repository(&folder.0, "clean");
    commit(&folder.0, "one");
    remote(&folder.0, &["main"]);
    git(&folder.0, "checkout -q -b topic --track origin/main");
    commit(&folder.0, "two");
    git(&folder.0, "branch -q -f main main~1");
    assert!(ask(&folder.0, "git rebase").is_none());
    git(&folder.0, "push -q --force origin main");
    for command in ["git rebase", "git fetch && git rebase"] {
        let (_, question) = ask(&folder.0, command).unwrap();
        assert!(question.contains(" one\""), "{question}");
        assert!(!question.contains(" two\""), "{question}");
    }

    let folder = Folder::new("the same change in another commit");
    repository(&folder.0, "put back and pushed");
    git(&folder.0, "switch -q main");
    git(&folder.0, "reset -q --hard topic~1");
    git(&folder.0, "commit -q --amend -m better");
    git(&folder.0, "switch -q topic");
    // The remote's copy is another one after this.
    let (_, question) = ask(&folder.0, "git rebase --keep-base --fork-point").unwrap();
    assert!(
        question.contains("replace or leave out 2 commits"),
        "{question}"
    );
    git(&folder.0, "update-ref -d refs/remotes/origin/topic");
    assert!(ask(&folder.0, "git rebase").is_none());
    git(&folder.0, "branch -q base topic~3");
    let command =
        "git switch main && git rebase --force-rebase base && git switch topic && git rebase";
    assert!(ask(&folder.0, command).is_none());

    let folder = Folder::new("a later version of a commit");
    repository(&folder.0, "local stack");
    let asks = |command: &str| {
        git(&folder.0, "switch -q topic");
        ask(&folder.0, command).is_some()
    };
    git(&folder.0, "switch -q part");
    fs::write(folder.0.join("first.txt"), "better\n").unwrap();
    git(&folder.0, "commit -q -a --amend --no-edit");
    assert!(!asks("git rebase"));
    git(&folder.0, "rebase -q main part");
    assert!(!asks("git rebase"));
    // Others, made in the same second.
    git(&folder.0, "switch -q part");
    git(&folder.0, "reset -q --hard main");
    commit(&folder.0, "third");
    assert!(asks("git rebase"));
    let amended = "git switch part && git commit --amend --no-edit && git switch topic";
    assert!(asks(&format!("{amended} && git rebase")));
}

#[test]
fn the_question_names_what_would_be_destroyed() {
    let folder = Folder::new("names");
    repository(&folder.0, "unstaged");
    fs::write(folder.0.join("b.txt"), "work\n").unwrap();
    for name in ["1", "2", "3", "4", "5\n\"6", "7"] {
        fs::write(folder.0.join(name), "work\n").unwrap();
    }
    let question = |command| ask(&folder.0, command).unwrap().1;
    assert_eq!(
        question("git reset --hard"),
        "`git reset --hard` would destroy uncommitted changes to \"a.txt\", \"b.txt\"."
    );
    assert_eq!(
        question("git checkout -- a.txt"),
        "`git checkout -- <paths>` would destroy uncommitted changes to \"a.txt\"."
    );
    assert_eq!(
        question("git add . && git reset --hard"),
        "`git reset --hard` would destroy uncommitted changes to \"a.txt\", \"b.txt\", \
         and files git does not track: \"1\", \"2\", \"3\", \"4\", \"5\\n\\\"6\" and 1 more."
    );
    for (command, form) in [
        ("git restore .", "git restore"),
        ("git checkout -f", "git checkout -f"),
        ("git checkout -f main", "git checkout -f"),
        ("git switch -f main", "git switch -f"),
        (
            "git switch --discard-changes main",
            "git switch --discard-changes",
        ),
    ] {
        assert_eq!(
            question(command),
            format!("`{form}` would destroy uncommitted changes to \"a.txt\", \"b.txt\".")
        );
    }
    let merge = question("git add a.txt b.txt && git reset --merge");
    let changes = "`git reset --merge` would destroy uncommitted changes to \"a.txt\", \"b.txt\"";
    assert!(merge.starts_with(changes), "{merge}");
    let both = question("git reset --hard && git clean -f");
    assert!(
        both.contains(
            "`git reset --hard` would destroy uncommitted changes to \"a.txt\", \"b.txt\"."
        )
    );
    assert!(both.contains("`git clean` would destroy files git does not track: "));
    assert!(both.contains(r#""1", "2", "3", "4""#), "{both}");
    // Where the command only may destroy these, the question does not say that it would.
    for unsure in [
        r#"git checkout "$BRANCH""#,
        r#"git checkout "${1:-main}""#,
        "git checkout $(git rev-parse --abbrev-ref HEAD)",
        "git reset $(git merge-base main HEAD)",
        r#"git checkout -- "$FILE""#,
        r#"git clean "$FOLDER""#,
        r#"git restore "$FILE""#,
        "git restore $OPTIONS a.txt",
        "git switch $OPTIONS main",
    ] {
        let unsure = question(unsure);
        let start = "Bonsai's guard cannot tell whether this would destroy ";
        assert!(unsure.starts_with(start), "{unsure}");
    }
    let sure = question(r#"git reset --hard "$COMMIT""#);
    assert!(sure.starts_with("`git reset --hard` would"), "{sure}");
    // Only the command's own paths, also after a command that may change what is at risk.
    let own = question("git stash && git checkout -- b.txt");
    assert!(
        own.contains(r#"uncommitted changes to "b.txt", unless"#),
        "{own}"
    );
}

#[test]
fn the_question_leaves_open_what_an_earlier_part_saves() {
    let folder = Folder::new("saved");
    repository(&folder.0, "unstaged");
    fs::write(folder.0.join("notes.txt"), "work\n").unwrap();
    let question = |command| ask(&folder.0, command).unwrap().1;
    let change = "destroy uncommitted changes to \"a.txt\"";
    let file = "destroy files git does not track: \"notes.txt\"";
    let unless = ", unless an earlier part of the command saves them first";
    // Some of these save it and some do not.
    for (command, form, lost) in [
        ("git stash && git reset --hard", "git reset --hard", change),
        ("git stash -u && git clean -fd", "git clean", file),
        ("git stash && git clean -fd", "git clean", file),
        (
            "git commit -qam wip && git restore a.txt",
            "git restore",
            change,
        ),
        (
            "git commit --dry-run -a; git restore a.txt",
            "git restore",
            change,
        ),
        (
            "git add . && git restore --staged a.txt && git commit -qm wip && git restore a.txt",
            "git restore",
            change,
        ),
        (
            "git add . ':!a.txt' && git commit -qm wip && git restore a.txt",
            "git restore",
            change,
        ),
        (
            "git add -A && git reset -- notes.txt && git commit -qm wip && git clean -fd notes.txt",
            "git clean",
            file,
        ),
    ] {
        let question = question(command);
        let expected = format!("`{form}` would {lost}{unless}.");
        assert!(question.starts_with(&expected), "{command}: {question}");
    }
    // These save nothing.
    for command in [
        "git stash list && git reset --hard",
        "git add -A && git reset --hard",
    ] {
        assert!(!question(command).contains(unless), "{command}");
    }
    // Nor does `git clean` take a file that git still tracks.
    let question = question("git reset && git clean -fd");
    let expected = format!(
        "Bonsai's guard cannot tell whether this would {change}: an earlier part of the command may make git stop \
         tracking them."
    );
    assert!(question.ends_with(&expected), "{question}");
}

#[test]
fn the_question_says_that_a_fetch_may_bring_a_file() {
    let folder = Folder::new("fetch");
    repository(&folder.0, "clone with notes");
    let question = |command| ask(&folder.0, command).unwrap().1;
    let may = "Bonsai's guard cannot tell whether this would destroy files git does not track: \
               \"notes.txt\": an earlier part of the command fetches commits.";
    for command in [
        "git fetch && git reset --hard origin/main",
        "git pull && git reset --hard origin/main",
        "git fetch && git checkout origin/main -- .",
    ] {
        assert_eq!(question(command), may);
    }
    fs::write(folder.0.join("a.txt"), "work\n").unwrap();
    assert_eq!(
        question("git fetch && git reset --hard origin/main"),
        format!("`git reset --hard` would destroy uncommitted changes to \"a.txt\". {may}")
    );
}

#[test]
fn the_question_names_what_another_commit_does_not_ignore() {
    let folder = Folder::new("rules");
    repository(&folder.0, "clean");
    let write = |name: &str, text: &str| fs::write(folder.0.join(name), text).unwrap();
    for name in ["sub/deep", "sub/[x]", "out", "own"] {
        fs::create_dir_all(folder.0.join(name)).unwrap();
    }
    write(".gitignore", "*.log\n");
    git(&folder.0, "checkout -q -b bare");
    // Each line is of another kind: at the top only, a folder, taken back, and with a space at its end.
    write(
        ".gitignore",
        "/top\nout/\n*.o\n!kept.o\nspace \nheld\\ \n*.log\n",
    );
    git(&folder.0, "add .");
    git(&folder.0, "commit -q -m rules");
    git(&folder.0, "checkout -q main");
    git(&folder.0, "merge -q bare");
    write("sub/.gitignore", "/here\ndeep/z\nany/\n*.tmp\n!kept.tmp\n");
    write("sub/[x]/.gitignore", "y\n");
    git(&folder.0, "add .");
    git(&folder.0, "commit -q -m nested");
    write("own/.gitignore", "*\n");
    for name in ["top", "out/1", "a.o", "space", "held ", "x.log", "own/1"] {
        write(name, "work\n");
    }
    for name in ["here", "deep/z", "deep/y.o", "[x]/y"] {
        write(&format!("sub/{name}"), "work\n");
    }
    fs::create_dir(folder.0.join("sub/deep/any")).unwrap();
    write("sub/deep/any/1", "work\n");
    let question = |command| ask(&folder.0, command).map(|(_, question)| question);
    assert_eq!(question("git clean -fd"), None);
    let nested = r#"`git clean` would destroy files git ignores: "sub/[x]/y", "sub/deep/any/", "sub/deep/z", "sub/here"."#;
    assert_eq!(
        question("git checkout bare && git clean -fd").as_deref(),
        Some(nested)
    );
    assert_eq!(
        question("git checkout main~2 && git clean -fd ':!sub'").as_deref(),
        Some(
            r#"`git clean` would destroy files git ignores: "a.o", "held ", "out/", "space", "top"."#
        )
    );
    // It has a rule more, and git says which files it takes by the one that counts last.
    git(&folder.0, "checkout -q bare");
    write(".gitignore", "*.log\n!x.log\n");
    git(&folder.0, "commit -q -a -m less");
    git(&folder.0, "checkout -q main");
    assert_eq!(
        question("git checkout bare && git clean -f '*.log'").as_deref(),
        Some(r#"`git clean` would destroy files git ignores: "x.log"."#)
    );
    let once = question("git checkout main~2 && git clean -fdx top").unwrap();
    assert_eq!(
        once,
        r#"`git clean` would destroy files git does not track: "top"."#
    );
    // Neither is ignored now.
    write("sub/kept.tmp", "work\n");
    write("sub/deep/here", "work\n");
    assert_eq!(
        question("git checkout bare && git clean -fd sub/kept.tmp sub/deep/here").as_deref(),
        Some(
            r#"`git clean` would destroy files git does not track: "sub/deep/here", "sub/kept.tmp"."#
        )
    );
    let unknown = question("git checkout \"$BRANCH\" && git clean -f x.log").unwrap();
    assert_eq!(
        unknown,
        "Bonsai's guard cannot tell whether this would destroy files git ignores: \"x.log\": an earlier part of the \
         command may move the branch."
    );
    // The other commit ignores a file in a folder that goes as a whole now.
    git(&folder.0, "checkout -q bare");
    fs::create_dir(folder.0.join("sub/new")).unwrap();
    write("sub/new/1", "work\n");
    write("sub/new/2.tmp", "work\n");
    assert_eq!(
        question("git checkout main && git clean -fd sub/new").as_deref(),
        Some(r#"`git clean` would destroy files git does not track: "sub/new/"."#)
    );
}

#[test]
fn the_rules_of_a_commit_are_read_as_git_reads_them() {
    let folder = Folder::new("reads");
    repository(&folder.0, "other rules");
    let write = |name: &str, text: &str| {
        let file = folder.0.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    let commit = |name: &str| {
        git(&folder.0, "add .");
        git(&folder.0, &format!("commit -q -m {name}"));
    };
    let question = |command| ask(&folder.0, command).map(|(_, question)| question);
    let loses = |kind: &str, names: &str| {
        let question = format!("`git clean` would destroy files git {kind}: {names}.");
        Some(question)
    };
    let to_bare = "git checkout bare && git clean -fd";

    // Each of these changes what git prints about the rules.
    write(".gitignore", "*.log\nout/\n");
    write(".gitattributes", "* binary\n");
    commit("binary");
    write("out/1", "work\n");
    let both = loses("ignores", r#""out/", "x.log""#);
    assert_eq!(question(to_bare), both);
    for setting in [
        "color.ui always",
        "grep.lineNumber true",
        "grep.column true",
        "grep.patternType fixed",
    ] {
        git(&folder.0, &format!("config {setting}"));
        assert_eq!(question(to_bare), both, "{setting}");
    }
    let sub = ask(
        &folder.0.join("sub"),
        "git checkout bare && git clean -fd ..",
    );
    assert_eq!(
        sub.unwrap().1,
        both.unwrap()
            .replace("\"out", "\"../out")
            .replace("\"x", "\"../x")
    );

    // A merge may keep the rules of either.
    let mixed = question("git merge bare && git clean -fd").unwrap();
    assert!(mixed.contains("cannot tell"), "{mixed}");

    // Below a path, git goes into a folder that has no tracked file also without `-d`.
    let out = question("git checkout bare && git clean -f out");
    assert_eq!(out, loses("ignores", r#""out/""#));
    let top = question("git checkout bare && git clean -f");
    assert_eq!(top, loses("ignores", r#""x.log""#));

    // The first tracks a file in a folder of `sub`, and the rules of the second stand in a folder that sorts before the
    // file at the top.
    git(&folder.0, "checkout -q -b deep bare");
    write("sub/deep/tracked.txt", "of the branch\n");
    git(&folder.0, "add sub");
    git(&folder.0, "commit -q -m deep");
    git(&folder.0, "checkout -q -b above main");
    write(".github/.gitignore", "!x.log\n");
    git(&folder.0, "add .github");
    git(&folder.0, "commit -q -m above");
    git(&folder.0, "checkout -q main");
    fs::remove_file(folder.0.join("x.log")).unwrap();
    write(".github/x.log", "work\n");
    let above = question("git checkout above && git clean -fd");
    assert_eq!(above, loses("ignores", r#"".github/""#));
    fs::remove_dir_all(folder.0.join(".github")).unwrap();
    write("sub/x.log", "work\n");
    write("sub/deep/1", "work\n");
    let deep = question("git checkout deep && git clean -f").unwrap();
    assert!(deep.contains(r#"git ignores: "sub/x.log""#), "{deep}");
    fs::remove_dir_all(folder.0.join("sub/deep")).unwrap();
    fs::remove_file(folder.0.join("sub/x.log")).unwrap();
    fs::remove_dir_all(folder.0.join("out")).unwrap();

    // Only what the other commit ignores goes with `-X`.
    write("notes.txt", "work\n");
    write("x.tmp", "work\n");
    let only = question("git checkout more && git clean -fdX");
    assert_eq!(only, loses("does not track", r#""x.tmp""#));
    fs::remove_file(folder.0.join("notes.txt")).unwrap();
    fs::remove_file(folder.0.join("x.tmp")).unwrap();

    // An editor may put a mark before the first rule, and a comment is none.
    write(".gitignore", "\u{feff}*.log\n#note\nown.txt\n");
    commit("marked");
    write("x.log", "work\n");
    write("#note", "work\n");
    let marked = question(to_bare).unwrap();
    let names = r##"git does not track: "#note", and files git ignores: "x.log"."##;
    assert!(marked.ends_with(names), "{marked}");
    fs::remove_file(folder.0.join("#note")).unwrap();

    // What the user's own rules ignore too, where no setting names a file, stays ignored.
    write(".git/home/.config/git/ignore", "own.txt\n");
    write("own.txt", "work\n");
    fs::remove_file(folder.0.join("x.log")).unwrap();
    let homes = [
        ("HOME", ".git/home"),
        ("XDG_CONFIG_HOME", ".git/home/.config"),
    ];
    for (variable, home) in homes {
        let output = guard_on(&input(to_bare, &folder.0, false).to_string(), |engine| {
            engine
                .env_remove("XDG_CONFIG_HOME")
                .env(variable, folder.0.join(home));
        });
        assert_eq!(answer(&output), None, "{variable}");
    }
    fs::remove_file(folder.0.join("own.txt")).unwrap();

    // Neither commit has a rule, and then git cannot read one of them.
    git(&folder.0, "checkout -q bare");
    git(&folder.0, "branch -q -f more deep");
    write("notes.txt", "work\n");
    let to_more = "git checkout more && git clean -fd -e notes.txt";
    assert_eq!(question(to_more), None);
    let tree = git(&folder.0, "rev-parse more^{tree}");
    let (start, rest) = tree.trim().split_at(2);
    fs::remove_file(folder.0.join(format!(".git/objects/{start}/{rest}"))).unwrap();
    let unread = question(to_more).unwrap();
    assert!(
        unread.contains("git cannot read this repository"),
        "{unread}"
    );

    // The other commit has the submodule at a commit that this clone does not have.
    let folder = Folder::new("reads a submodule");
    repository(&folder.0, "recursing submodule");
    let entry = format!("160000,{},lib", "1".repeat(40));
    git(&folder.0, &format!("update-index --cacheinfo {entry}"));
    let tree = git(&folder.0, "write-tree");
    let ahead = git(
        &folder.0,
        &format!("commit-tree -p HEAD -m ahead {}", tree.trim()),
    );
    git(&folder.0, &format!("branch ahead {}", ahead.trim()));
    git(&folder.0, "read-tree HEAD");
    let command = "git reset --soft ahead && git clean -fd";
    assert_eq!(ask(&folder.0, command), None);
}

#[test]
fn a_name_in_the_question_cannot_pass_for_its_text() {
    let folder = Folder::new("odd names");
    repository(&folder.0, "clean");
    for odd in ['\u{2028}', '\u{202e}', '\u{200b}', '\u{feff}'] {
        let file = folder.0.join(format!("x{odd}y"));
        fs::write(&file, "work\n").unwrap();
        let (_, question) = ask(&folder.0, "git clean -f").unwrap();
        fs::remove_file(file).unwrap();
        let escaped = format!("\"x\\u{{{:x}}}y\".", u32::from(odd));
        assert!(question.ends_with(&escaped), "{question}");
    }
    fs::write(folder.0.join("x".repeat(150)), "work\n").unwrap();
    let (_, question) = ask(&folder.0, "git clean -f").unwrap();
    let cut = format!(" \"{}…\".", "x".repeat(100));
    assert!(question.ends_with(&cut), "{question}");
}

#[test]
fn the_question_says_why_the_guard_cannot_tell() {
    let folder = Folder::new("reasons");
    let reason = |command| ask(&folder.0, command).unwrap().1;
    assert!(reason("git reset --hard").contains("cannot read a git repository in this folder"));
    repository(&folder.0, "clean");
    assert!(reason("git reset --hard gone").contains("names is not in this repository"));
    assert!(reason("git checkout gone -- a.txt").contains("names is not in this repository"));
    assert!(reason("git switch -f gone").contains("names is not in this repository"));
    for remote in ["one", "two"] {
        let branch = format!("update-ref refs/remotes/{remote}/topic HEAD");
        git(&folder.0, &branch);
    }
    assert!(reason("git switch -f topic").contains("more than one remote"));
    let long = Folder::new("long");
    repository(&long.0, "long listing");
    let (_, reason) = ask(&long.0, "git checkout many -- .").unwrap();
    assert!(
        reason.contains("lists more here than the guard reads"),
        "{reason}"
    );
}

#[test]
fn the_question_says_what_an_earlier_part_leaves_open() {
    let folder = Folder::new("open");
    repository(&folder.0, "stash");
    let reason = |command: &str| ask(&folder.0, command).unwrap().1;
    let stash = reason("git stash && git stash drop");
    let start = "Bonsai's guard cannot tell whether this would destroy the ";
    let older = format!("{start}stash \"WIP on main:");
    assert!(stash.starts_with(&older), "{stash}");
    assert!(
        stash.ends_with(": an earlier part of the command changes the stashes."),
        "{stash}"
    );
    // With a change, that is what goes.
    fs::write(folder.0.join("b.txt"), "work\n").unwrap();
    let new = format!("{start}changes that are not committed: ");
    for command in [
        "git stash && git stash drop",
        "git stash && git stash clear",
        "git stash apply && git stash && git stash drop",
    ] {
        let stash = reason(command);
        assert!(stash.starts_with(&new), "{stash}");
        assert!(stash.contains(&older), "{stash}");
    }
    for command in [
        "git stash && git stash drop 1",
        "git stash && git stash pop && git stash drop",
        "git stash && git stash apply && git stash clear",
    ] {
        let stash = reason(command);
        assert!(stash.starts_with(&older), "{stash}");
    }
    let push = reason("git push --force-with-lease \"$REMOTE\"");
    assert!(push.contains("is in a variable"), "{push}");
    let push = reason("git rebase --abort; git push --force-with-lease");
    assert!(
        push.contains("may change which branch `HEAD` is on"),
        "{push}"
    );
    // Without a change, it is what the commit held.
    let ahead = Folder::new("ahead");
    repository(&ahead.0, "pushed and ahead");
    for command in [
        "git reset HEAD~1 && git stash && git stash drop",
        "git rm --cached second.txt && git commit --amend --no-edit && git clean -fd",
    ] {
        let (_, reason) = ask(&ahead.0, command).unwrap();
        let start =
            "Bonsai's guard cannot tell whether this would lose 1 commit that no other branch";
        let end =
            " second\": an earlier part of the command may leave what it holds only in the folder.";
        assert!(
            reason.starts_with(start) && reason.ends_with(end),
            "{reason}"
        );
    }
}

#[test]
fn a_worktree_with_a_submodule_is_asked_about_with_force() {
    let folder = Folder::new("worktree with a submodule");
    repository(&folder.0, "submodule");
    git(&folder.0, "worktree add -q wt");
    // Git stops at a submodule by itself without force, whatever is in it.
    let lib = folder.0.join("wt/lib");
    git(&lib, "init -q");
    fs::write(lib.join("l.txt"), "work\n").unwrap();
    assert_eq!(ask(&folder.0, "git worktree remove wt"), None);
    let (_, reason) = ask(&folder.0, "git worktree remove --force wt").unwrap();
    assert!(
        reason.contains("destroy work in the worktree \"wt\": it may reach into a submodule"),
        "{reason}"
    );
}

#[test]
fn a_cd_is_followed_to_where_the_shell_goes() {
    let folder = Folder::new("followed");
    let [real, seen] = ["real/deep", "real/next"].map(|name| folder.0.join(name));
    let unseen = folder.0.join("next");
    for (place, state) in [(&seen, "clean"), (&unseen, "unstaged")] {
        fs::create_dir_all(place).unwrap();
        repository(place, state);
    }
    fs::create_dir(&real).unwrap();
    let link = folder.0.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let to = |place: &Path| format!("cd '{}' && git reset --hard", place.display());
    assert_eq!(ask(&folder.0, &to(&seen)), None);
    let (_, reason) = ask(&folder.0, &to(&unseen)).unwrap();
    assert!(reason.contains("\"a.txt\""), "{reason}");

    // The shell goes to `next`, and the system to `real/next`.
    let (_, reason) = ask(&folder.0, "cd ./link/../next && git reset --hard").unwrap();
    assert!(reason.contains("changes the folder"), "{reason}");

    // The shell takes `..` from the name it knows its folder by, which Claude Code does not give.
    let input = input("cd ../next && git reset --hard", &real, false).to_string();
    let known_as = |name: &Path| {
        answer(&guard_on(&input, |engine| {
            engine.env("PWD", name);
        }))
    };
    assert_eq!(known_as(&real), None);
    let (_, reason) = known_as(&link).unwrap();
    assert!(reason.contains("changes the folder"), "{reason}");
}

/// Runs something until it is once within its time. A busy machine slows many of the tries down and hardly all of them,
/// and what is slow by itself is slow every time.
fn within<Result>(budget: Duration, mut run: impl FnMut() -> Result) -> Result {
    let mut times = Vec::new();
    while times.len() < 10 {
        let start = Instant::now();
        let result = run();
        times.push(start.elapsed());
        if times.last() < Some(&budget) {
            return result;
        }
    }
    panic!("not once within {budget:?}: {times:?}");
}

#[test]
fn the_guard_answers_within_its_budget() {
    let folder = Folder::new("budget");
    repository(&folder.0, "untracked");
    let harmless = Duration::from_millis(100);
    let listed = Duration::from_millis(500);
    for (budget, command, expected) in [
        (harmless, "npm test", None),
        (harmless, "git status && git push", None),
        (listed, "git switch other", None),
        (listed, "git restore .", None),
        (listed, "cd ./sub && git checkout -f main", None),
        (listed, "git switch -f other", Some("ask")),
        (listed, "git branch -D other", Some("ask")),
        (
            listed,
            "git add -A && git commit --amend --no-edit && git push --force-with-lease",
            None,
        ),
        (
            listed,
            "git add . && git reset --hard other && git clean -fdx",
            Some("ask"),
        ),
    ] {
        let answer = within(budget, || ask(&folder.0, command));
        let decision = answer.as_ref().map(|(decision, _)| decision.as_str());
        assert_eq!(decision, expected, "{command}");
    }
}

#[test]
fn an_input_with_no_command_gets_no_answer() {
    for input in [
        "",
        "git reset --hard",
        r#"{"tool_input": {"command": "git reset --hard""#,
        "[]",
        "{}",
        r#"{"tool_input": {}}"#,
        r#"{"tool_input": {"command": 7}}"#,
        r#"{"tool_input": "git reset --hard"}"#,
        &"[".repeat(100_000),
    ] {
        let output = guard_on(input, |_| {});
        assert_eq!(answer(&output), None, "{input:.60}");
    }
}

#[test]
fn what_the_guard_cannot_read_is_asked_about() {
    let folder = Folder::new("unread");
    repository(&folder.0, "clean");
    let decision = |input: &str| answer(&guard_on(input, |_| {})).unwrap();

    let long = format!("git status # {}", "x".repeat(5 << 20));
    let (oversized, reason) = decision(&input(&long, &folder.0, false).to_string());
    assert_eq!(oversized, "ask");
    assert!(reason.contains("too long"), "{reason}");

    let harmless = |length: usize| "git status".to_owned() + &" ".repeat(length - 10);
    assert_eq!(ask(&folder.0, &harmless(64 << 10)), None);
    let (_, reason) = ask(&folder.0, &harmless((64 << 10) + 1)).unwrap();
    assert!(reason.contains("too long"), "{reason}");
    let long = input(&harmless((64 << 10) + 1), &folder.0, true);
    assert_eq!(decision(&long.to_string()).0, "deny");

    // Text under the cap that nests, or that costs more to follow the longer it gets.
    let doubled: Vec<_> = (0..60).map(|n| format!("A{}=$A{n}$A{n}", n + 1)).collect();
    let doubled = format!("A0=xxxxxxxx;{}", doubled.join(";"));
    let heredocs = "<<a ".repeat(8_000) + "\n" + &"x\n".repeat(16_000);
    let fill = |part: &str| part.repeat((64 << 10) / part.len());
    let nested = ["$(", "\"$(", "${a:-", "<(", "eval ", "a=(", "read a;"].map(fill);
    // Not too deep, but every depth copies what is inside it.
    let copied = "echo $(".repeat(31) + &" ".repeat(60_000) + &")".repeat(31);
    // Every here-document looks at every word of its line, and `a` makes the text be read twice.
    let scanned = "a=1;a=2;".to_owned()
        + &"x ".repeat(16_300)
        + &"<<a".repeat(6_000)
        + "\n"
        + &"a\n".repeat(6_000)
        + "git reset --hard";
    // Each unknown word may be the program, with all that follows as its arguments.
    let unknown = "sudo ".to_owned() + &"$x ".repeat(20_000);
    // The budget counts steps, so the answer is the same on a slow machine, and no clock is needed.
    for costly in nested
        .into_iter()
        .chain([doubled, heredocs, copied, scanned, unknown])
    {
        let (decision, reason) = ask(&folder.0, &costly).unwrap();
        assert_eq!(decision, "ask", "{costly:.20}");
        assert!(reason.contains("nests too deep"), "{reason}");
    }

    let no_folder = r#"{"tool_input": {"command": "git reset --hard"}}"#;
    assert_eq!(decision(no_folder).0, "ask");
    let gone = input("git reset --hard", &folder.0.join("gone"), false);
    assert_eq!(decision(&gone.to_string()).0, "ask");
}

#[test]
fn a_command_that_takes_too_long_to_follow_is_asked_about_in_time() {
    let folder = Folder::new("long");
    repository(&folder.0, "clean");
    // Each form goes through all the parts before it, in every way they may go.
    let parts = "git merge x; ".repeat(5)
        + &"git commit -m x && git branch -f a && ".repeat(1_500)
        + "git status";
    let (answer, reason) = within(Duration::from_millis(1950), || ask(&folder.0, &parts)).unwrap();
    assert_eq!(answer, "ask");
    assert!(reason.contains("takes too long to follow"), "{reason}");
}

#[test]
fn a_missing_or_slow_git_is_asked_about_in_time() {
    let folder = Folder::new("git");
    repository(&folder.0, "clean");
    let programs = Folder::new("programs");
    let listed = input("git reset --hard", &folder.0, false).to_string();
    let harmless = input("git status", &folder.0, false).to_string();
    // The launcher stops the engine after two seconds.
    let with_programs = |input: &str| {
        within(Duration::from_millis(1950), || {
            answer(&guard_on(input, |engine| {
                engine.env("PATH", &programs.0);
            }))
        })
    };
    let (decision, reason) = with_programs(&listed).unwrap();
    assert_eq!(decision, "ask");
    assert!(reason.contains("cannot run git"), "{reason}");
    assert_eq!(with_programs(&harmless), None, "no git");

    // Its child keeps the pipe open, and has to end with it.
    let child = programs.0.join("child");
    let slow = format!("/bin/sleep 30 &\necho $! > '{}'\nwait\n", child.display());
    program(&programs.0, &slow);
    let many = input(&"git reset --hard; ".repeat(1_000), &folder.0, false).to_string();
    for listed in [&listed, &many] {
        let (decision, reason) = with_programs(listed).unwrap();
        assert_eq!(decision, "ask");
        assert!(reason.contains("did not answer in time"), "{reason}");
        assert_ends(&child);
    }
    assert_eq!(with_programs(&harmless), None, "slow git");
}

/// Waits for the process whose number a file holds to end.
fn assert_ends(file: &Path) {
    let process = fs::read_to_string(file).unwrap();
    let alive = || {
        let mut ps = Command::new("/bin/ps");
        ps.args(["-o", "stat=", "-p", process.trim()]);
        let state = super::run(&mut ps, piped).stdout;
        // One that nothing has waited for yet is dead too.
        !state.is_empty() && !state.starts_with(b"Z")
    };
    let end = Instant::now() + Duration::from_secs(5);
    while alive() {
        assert!(Instant::now() < end, "git's child outlived the guard");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_git_that_ends_its_output_and_stays_is_asked_about() {
    let folder = Folder::new("stays");
    let programs = Folder::new("staying");
    let child = programs.0.join("child");
    let stays = format!(
        "exec >&-\n/bin/sleep 120 &\necho $! > '{}'\nwait\n",
        child.display()
    );
    program(&programs.0, &stays);
    let listed = input("git reset --hard", &folder.0, false).to_string();
    let start = Instant::now();
    let output = guard_on(&listed, |engine| {
        engine.env("PATH", &programs.0);
    });
    // Far from both the guard's deadline and the end of the sleep, so that a slow machine passes.
    assert!(start.elapsed() < Duration::from_secs(60));
    let (decision, reason) = answer(&output).unwrap();
    assert_eq!(decision, "ask");
    assert!(reason.contains("did not answer in time"), "{reason}");
    assert_ends(&child);
}

/// Puts a program named `git` in a folder.
fn program(folder: &Path, script: &str) {
    use std::os::unix::fs::PermissionsExt;

    let path = folder.join("git");
    fs::write(&path, format!("#!/bin/sh\n{script}")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn a_command_that_is_not_listed_starts_no_git() {
    let folder = Folder::new("quiet");
    let programs = Folder::new("marking");
    let mark = programs.0.join("mark");
    program(&programs.0, &format!("echo x > '{}'\n", mark.display()));
    let marks = |command: &str| {
        let input = input(command, &folder.0, false).to_string();
        guard_on(&input, |engine| {
            engine.env("PATH", &programs.0);
        });
        mark.exists()
    };
    for command in ["npm test", "git status", "git commit -m x && git push"] {
        assert!(!marks(command), "{command}");
    }
    assert!(marks("git reset --hard"), "the mark was not made");
}

#[test]
fn a_setting_that_drops_the_need_for_force_is_read() {
    let folder = Folder::new("force");
    repository(&folder.0, "untracked");
    assert_eq!(ask(&folder.0, "git clean -d"), None);
    git(&folder.0, "config clean.requireForce false");
    assert!(ask(&folder.0, "git clean -d").is_some());
}

#[test]
fn a_setting_that_makes_a_fetch_prune_is_read() {
    let folder = Folder::new("prune");
    repository(&folder.0, "branches");
    let command = "git fetch && git branch -D shared";
    assert_eq!(ask(&folder.0, command), None);
    git(&folder.0, "config fetch.prune true");
    let (_, reason) = ask(&folder.0, command).unwrap();
    assert!(
        reason.contains("may change which branches there are"),
        "{reason}"
    );
    // The branch that the remote calls its own stays.
    git(
        &folder.0,
        "symbolic-ref refs/remotes/origin/HEAD refs/remotes/origin/shared",
    );
    assert_eq!(ask(&folder.0, command), None);
}

#[test]
fn a_setting_that_says_where_a_push_goes_is_read() {
    let folder = Folder::new("push");
    repository(&folder.0, "rewritten");
    let reason = |command: &str| ask(&folder.0, command).map(|(_, reason)| reason);
    let push = "git push --force-with-lease";
    let config = |setting: &str| git(&folder.0, &format!("config {setting}"));
    git(&folder.0, "checkout -q main");
    assert_eq!(reason(push), None);
    for (name, value, why) in [
        ("push.default", "matching", "may reach any branch"),
        ("remote.origin.push", "refs/heads/*", "may reach any branch"),
        (
            "--add remote.origin.fetch",
            "+refs/heads/topic:refs/remotes/elsewhere/topic",
            "keeps the branches of the remote in another place",
        ),
    ] {
        config(&format!("{name} {value}"));
        let reason = reason(push).unwrap();
        assert!(reason.contains(why), "{reason}");
        let name = name.trim_start_matches("--add ");
        config(&format!("--fixed-value --unset {name} {value}"));
    }
    git(&folder.0, "checkout -q other");
    config("branch.other.remote origin");
    config("branch.other.merge refs/heads/topic");
    assert_eq!(reason(push), None);
    config("push.default upstream");
    assert!(reason(push).unwrap().contains("1 commit from \"topic\""));

    // Another branch of the remote has the commit, and what the remote calls `HEAD` is no other one.
    let push = "git push --force-with-lease origin topic";
    assert!(reason(push).is_some());
    let head = "refs/remotes/origin/HEAD refs/remotes/origin/topic";
    git(&folder.0, &format!("symbolic-ref {head}"));
    assert!(reason(push).is_some());
    // One of another remote does not help.
    git(
        &folder.0,
        "update-ref refs/remotes/backup/topic refs/remotes/origin/topic",
    );
    assert!(reason(push).is_some());
    git(
        &folder.0,
        "update-ref refs/remotes/origin/again refs/remotes/origin/topic",
    );
    assert_eq!(reason(push), None);

    // What a push gives the remote does not get lost here, but it may give it something else.
    git(&folder.0, "checkout -q topic");
    let pushed = "git push && git reset --hard main";
    config("push.default simple");
    assert_eq!(reason(pushed), None);
    config("push.default matching");
    assert!(reason(pushed).is_some());
    config("push.default simple");
    config("remote.origin.push refs/heads/main");
    assert!(reason(pushed).is_some());
}

#[test]
fn a_lease_that_names_a_commit_is_judged_by_that_commit() {
    let folder = Folder::new("lease");
    repository(&folder.0, "overtaken");
    let commit = |name: &str| {
        git(&folder.0, &format!("rev-parse {name}"))
            .trim()
            .to_owned()
    };
    let there = git(&folder.0, "--git-dir .git/remote.git rev-parse topic");
    let there = there.trim();
    fs::write(folder.0.join("a.txt"), "ahead\n").unwrap();
    git(&folder.0, "commit -q -a -m ahead");
    let push = |rest: &str| {
        ask(&folder.0, &format!("git push --force-with-lease={rest}")).map(|(_, reason)| reason)
    };
    // Somebody else's commit is there, which this clone has only heard of.
    let unseen = "cat-file --batch-all-objects --batch-check=%(objectname)";
    let objects = git(&folder.0, unseen);
    assert!(objects.contains(there), "git has to know it for this test");
    for rest in [
        format!("topic:{there} origin topic"),
        format!("refs/heads/topic:{there} origin HEAD"),
        format!("topic:{there}"),
        format!("topic:{there} --force-if-includes origin topic"),
        format!("topic:{there} ./.git/remote.git topic"),
    ] {
        let reason = push(&rest).unwrap();
        assert!(reason.contains("unseen\""), "{rest}: {reason}");
    }
    // This clone does not have it.
    let nowhere = "1234567".repeat(6)[..40].to_owned();
    let reason = push(&format!("topic:{nowhere} origin topic")).unwrap();
    assert!(
        reason.contains("the lease names a commit that is not in this repository"),
        "{reason}"
    );
    let reason = push("topic:$LAST origin topic").unwrap();
    assert!(reason.contains("in a variable"), "{reason}");
    // It is where this clone last saw the branch, which a fetch does not change.
    let last = commit("origin/topic");
    assert_eq!(push(&format!("topic:{last} origin topic")), None);
    let fetched = format!("git fetch && git push --force-with-lease=topic:{last} origin topic");
    assert_eq!(ask(&folder.0, &fetched), None);
}

#[test]
fn an_amend_is_asked_about_where_a_remote_has_the_branch() {
    let folder = Folder::new("counterparts");
    repository(&folder.0, "pushed");
    let amends = || ask(&folder.0, "git commit --amend").is_some();
    assert!(
        amends(),
        "a remote has a branch of that name, which it follows"
    );
    git(&folder.0, "branch --unset-upstream");
    assert!(amends(), "a remote has a branch of that name");
    git(&folder.0, "branch -m renamed");
    assert!(!amends(), "no branch of a remote stands for it");
    git(&folder.0, "branch -q -u origin/topic");
    assert!(amends(), "it follows a branch of a remote");
    git(&folder.0, "update-ref -d refs/remotes/origin/topic");
    assert!(!amends(), "the branch it follows is gone");
    git(&folder.0, "update-ref refs/remotes/fork/renamed HEAD");
    assert!(amends(), "another remote has a branch of that name");
    // It follows a branch of this repository.
    git(&folder.0, "branch -q -m again");
    git(&folder.0, "branch -q -u main");
    assert!(!amends(), "it follows a branch of this repository");
    git(&folder.0, "update-ref refs/remotes/origin/again HEAD~1");
    assert!(!amends(), "only another branch of a remote has the commit");
    assert_eq!(ask(&folder.0, "git rebase -i HEAD~1"), None);
}

#[test]
fn a_filter_of_the_repository_does_not_run() {
    let folder = Folder::new("filter");
    repository(&folder.0, "clean");
    fs::write(folder.0.join(".gitattributes"), "*.txt filter=own\n").unwrap();
    git(&folder.0, "add .");
    git(&folder.0, "commit -q -m attributes");
    let mark = folder.0.join("mark.log");
    let settings = format!(
        "[filter \"own\"]\n\tclean = \"echo x > '{}'; cat\"\n",
        mark.display()
    );
    // The same size as before, so that git has to read it.
    fs::write(folder.0.join("a.txt"), "Committed\n").unwrap();
    let file = folder.0.with_extension("settings");
    fs::write(&file, settings).unwrap();
    let asked = |command: &str, global: &Path| {
        let input = input(command, &folder.0, false).to_string();
        answer(&guard_on(&input, |engine| {
            engine.env("GIT_CONFIG_GLOBAL", global);
        }))
        .map(|(decision, reason)| {
            assert_eq!(decision, "ask");
            reason
        })
    };
    let set = |place: &str| {
        let mut set = Command::new("git");
        set.args(["config", place, "include.path"])
            .arg(&file)
            .current_dir(&folder.0);
        assert!(super::run(isolated(&mut set), piped).status.success());
    };
    let nowhere = Path::new("/dev/null");
    let unset = |place: &str| git(&folder.0, &format!("config {place} --unset include.path"));
    git(&folder.0, "config extensions.worktreeConfig true");
    for place in ["--local", "--worktree"] {
        set(place);
        for command in [
            "git reset --hard",
            "git checkout -- .",
            "git checkout other -- .",
            "git add . && git reset --hard",
            "git clean -fd",
        ] {
            let reason = asked(command, nowhere).unwrap();
            assert!(reason.contains("filter"), "{command}: {reason}");
            assert!(!mark.exists(), "{place}: {command} ran the filter");
        }
        unset(place);
    }
    // These look at the files too: one where a worktree goes, the other for what there is to stash.
    git(&folder.0, "worktree add -q wt");
    fs::write(folder.0.join("wt/a.txt"), "Committed\n").unwrap();
    set("--local");
    for command in [
        "git worktree remove wt",
        "git worktree remove --force wt",
        "git stash && git stash drop",
    ] {
        let reason = asked(command, nowhere).unwrap();
        assert!(reason.contains("filter"), "{command}: {reason}");
        assert!(!mark.exists(), "{command} ran the filter");
    }
    unset("--local");
    // The user's own filter runs, or the guard would not see what git sees.
    let reason = asked("git checkout -- .", &file).unwrap();
    assert!(reason.contains("\"a.txt\""), "{reason}");
    assert!(mark.exists(), "the user's filter did not run");
    fs::remove_file(file).unwrap();
}

#[test]
fn a_program_of_a_submodule_does_not_run() {
    use std::os::unix::fs::PermissionsExt;

    let folder = Folder::new("submodule program");
    repository(&folder.0, "submodule");
    let lib = folder.0.join("lib");
    fs::write(lib.join(".gitattributes"), "*.txt filter=own diff=own\n").unwrap();
    // The same size as before, so that git has to read it.
    fs::write(lib.join("l.txt"), "Committed\n").unwrap();
    // One program for everything, in a place that git reads as one word.
    let programs = Folder(std::env::temp_dir().join(format!("bonsai-{}-own", std::process::id())));
    fs::create_dir(&programs.0).unwrap();
    let mark = programs.0.join("mark");
    program(&programs.0, &format!("echo x >'{}'\ncat\n", mark.display()));
    let own = programs.0.join("git");
    // A hook git may run when it writes the index.
    fs::copy(&own, programs.0.join("post-index-change")).unwrap();
    let mode = fs::Permissions::from_mode(0o755);
    fs::set_permissions(programs.0.join("post-index-change"), mode).unwrap();
    for name in [
        "filter.own.clean",
        "filter.own.process",
        "core.fsmonitor",
        "diff.external",
        "diff.own.command",
        "diff.own.textconv",
    ] {
        git(&lib, &format!("config {name} {}", own.display()));
    }
    git(
        &lib,
        &format!("config core.hooksPath {}", programs.0.display()),
    );
    for command in [
        "git reset --hard",
        "git reset --hard --recurse-submodules",
        "git reset --hard file",
        "git reset --hard other",
        r#"git reset --hard "$COMMIT""#,
        "git checkout -- .",
        "git checkout HEAD -- lib",
        "git checkout file",
        "git checkout lib",
        "git add . && git reset --hard",
        "git add -f . && git reset --hard",
        "git checkout other && git clean -ffdx",
        "git clean -ffdx",
        "git stash && git stash drop",
    ] {
        ask(&folder.0, command);
        assert!(!mark.exists(), "{command} ran a program of the submodule");
    }
    // The filter runs when git looks inside, also with the settings of the guard's own reads.
    let mut diff = Command::new("git");
    diff.args(["-c", "core.fsmonitor=false", "diff", "--name-only", "HEAD"])
        .current_dir(&folder.0);
    super::run(isolated(&mut diff), piped);
    assert!(mark.exists(), "git has not run the submodule's program");
}

#[test]
fn the_guard_runs_no_program_of_the_repository_and_writes_no_index_content() {
    let folder = Folder::new("programs of its own");
    repository(&folder.0, "unstaged");
    // Something for every form to look at.
    git(&folder.0, "stash -q");
    git(&folder.0, "worktree add -q -b topic wt");
    git(&folder.0, "update-ref refs/remotes/origin/main other");
    for changed in ["a.txt", "wt/a.txt"] {
        fs::write(folder.0.join(changed), "work\n").unwrap();
    }
    // Settings that name programs. A filter has a test of its own.
    let programs =
        Folder(std::env::temp_dir().join(format!("bonsai-{}-hooks", std::process::id())));
    fs::create_dir(&programs.0).unwrap();
    let mark = programs.0.join("mark");
    program(&programs.0, &format!("echo x >'{}'\n", mark.display()));
    let own = programs.0.join("git");
    let hooks = folder.0.join(".git/hooks");
    fs::create_dir_all(&hooks).unwrap();
    for place in [&programs.0, &hooks] {
        fs::copy(&own, place.join("post-index-change")).unwrap();
    }
    fs::write(folder.0.join(".git/info/attributes"), "*.txt diff=own\n").unwrap();
    for name in [
        "core.pager",
        "pager.status",
        "pager.diff",
        "core.editor",
        "core.fsmonitor",
        "core.sshCommand",
        "core.askPass",
        "core.alternateRefsCommand",
        "diff.external",
        "diff.own.command",
        "diff.own.textconv",
        "gpg.program",
        "interactive.diffFilter",
        "sequence.editor",
        "alias.status",
        "alias.ls-tree",
    ] {
        git(&folder.0, &format!("config {name} {}", own.display()));
    }
    git(&folder.0, "config status.submoduleSummary true");
    // To show a signature, git runs a program. That of a stash and that of a commit do not have to be real.
    git(&folder.0, "config log.showSignature true");
    let signed = |name: &str| {
        let commit = git(&folder.0, &format!("cat-file commit {name}"));
        let signature =
            "gpgsig -----BEGIN PGP SIGNATURE-----\n x\n -----END PGP SIGNATURE-----\n\n";
        let file = programs.0.join("commit");
        fs::write(&file, commit.replacen("\n\n", &format!("\n{signature}"), 1)).unwrap();
        git(
            &folder.0,
            &format!("hash-object -t commit -w {}", file.display()),
        )
    };
    git(
        &folder.0,
        &format!("update-ref refs/stash {}", signed("refs/stash").trim()),
    );
    git(
        &folder.0,
        &format!("branch -f other {}", signed("other").trim()),
    );
    let index = folder.0.join(".git/index");
    let touched = fs::File::options()
        .write(true)
        .open(folder.0.join("b.txt"))
        .unwrap();
    let year = Duration::from_secs(365 * 24 * 60 * 60);
    touched
        .set_modified(std::time::SystemTime::now() - year)
        .unwrap();
    let _ = fs::remove_file(&mark);
    let before = fs::read(&index).unwrap();
    for hooks in ["", "a folder of its own"] {
        if !hooks.is_empty() {
            git(
                &folder.0,
                &format!("config core.hooksPath {}", programs.0.display()),
            );
        }
        for command in [
            "git reset --hard",
            "git reset --hard other",
            "git checkout -- .",
            "git checkout other -- .",
            "git checkout other",
            "git clean -fdx",
            "git add . && git reset --hard",
            "git fetch && git reset --hard origin/main",
            "git branch -D other",
            "git stash drop",
            "git worktree remove --force wt",
            "git push --force",
            "git push --force-with-lease",
            "git checkout other && git commit --amend",
            "git rebase --root",
            "git rm -f a.txt",
        ] {
            ask(&folder.0, command);
            assert!(!mark.exists(), "{command} ran a program of the repository");
            let same = fs::read(&index).unwrap() == before;
            assert!(same, "{command} wrote the index");
        }
    }
    // A file whose time alone changed holds no work.
    assert_eq!(ask(&folder.0, "git checkout -- b.txt"), None);
    // The hook runs, and the index is written, when git may do both.
    git(
        &folder.0,
        "-c core.fsmonitor=false -c diff.external= diff --name-only",
    );
    assert!(mark.exists(), "the hook did not run");
}

#[test]
fn the_guard_fetches_nothing() {
    let folder = Folder::new("partial");
    repository(&folder.0, "clean");
    let programs =
        Folder(std::env::temp_dir().join(format!("bonsai-{}-fetched", std::process::id())));
    fs::create_dir(&programs.0).unwrap();
    let mark = programs.0.join("mark");
    program(&programs.0, &format!("echo x >'{}'\n", mark.display()));
    // A clone that leaves objects at its remote, which git asks for them with this program.
    let own = programs.0.join("git");
    git(&folder.0, "config core.repositoryFormatVersion 1");
    git(&folder.0, "config extensions.partialClone origin");
    git(&folder.0, "config remote.origin.promisor true");
    git(&folder.0, "config remote.origin.url ./.git");
    let pack = format!("config remote.origin.uploadpack {}", own.display());
    git(&folder.0, &pack);
    let tree = git(&folder.0, "rev-parse other^{tree}");
    let (start, end) = tree.trim().split_at(2);
    // A stash whose files git would have to ask for.
    git(&folder.0, "update-ref --create-reflog refs/stash other");
    fs::remove_file(folder.0.join(".git/objects").join(start).join(end)).unwrap();
    // Stands for a git that knows neither the option nor the variable.
    let older = Folder::new("older");
    let path = std::env::var("PATH").unwrap();
    let forgets = format!(
        "case \" $* \" in *' --no-lazy-fetch '*) exit 129;; esac\n\
         unset GIT_NO_LAZY_FETCH\n\
         PATH='{path}' exec git \"$@\"\n"
    );
    program(&older.0, &forgets);

    for command in [
        "git reset --hard other",
        "git checkout other -- .",
        "git restore -s other .",
        "git switch -f other",
        "git branch -D other",
        "git stash drop",
        "git push --force",
        "git fetch && git push --force-with-lease",
    ] {
        assert!(ask(&folder.0, command).is_some(), "{command}");
        assert!(!mark.exists(), "{command} fetched");
        let input = input(command, &folder.0, false).to_string();
        let output = guard_on(&input, |engine| {
            engine.env("PATH", format!("{}:{path}", older.0.display()));
        });
        let (_, reason) = answer(&output).unwrap();
        assert!(reason.contains("at its remote"), "{command}: {reason}");
        assert!(!mark.exists(), "{command} fetched, with an older git");
    }
    let mut diff = Command::new("git");
    diff.args(["diff", "--cached", "--name-only", "other"])
        .current_dir(&folder.0);
    super::run(isolated(&mut diff), piped);
    assert!(mark.exists(), "git has not asked the remote");
}

/// Leaves the files of a branch at the remote, as `git clone --filter=tree:0` does. Each setting alone says so.
fn leave(folder: &Path, branch: &str, setting: &str) {
    git(folder, &format!("config {setting}"));
    let tree = git(folder, &format!("rev-parse {branch}^{{tree}}"));
    let (start, end) = tree.trim().split_at(2);
    fs::remove_file(folder.join(".git/objects").join(start).join(end)).unwrap();
}

#[test]
fn a_commit_whose_files_are_at_the_remote_is_still_a_commit() {
    for (number, setting) in [
        "extensions.partialClone origin",
        "remote.origin.promisor true",
        "remote.origin.partialCloneFilter tree:0",
    ]
    .iter()
    .enumerate()
    {
        let folder = Folder::new(&format!("treeless {number}"));
        repository(&folder.0, "untracked");
        leave(&folder.0, "other", setting);
        for command in [
            "git checkout other .",
            "git checkout other new.txt",
            "git reset --hard other",
        ] {
            let (_, reason) = ask(&folder.0, command).expect(command);
            assert!(reason.contains("at its remote"), "{command}: {reason}");
        }
        for command in ["git checkout other", "git switch other", "git reset --hard"] {
            assert_eq!(ask(&folder.0, command), None, "{command}");
        }
    }
    // Nobody can say that the branch leaves the submodule in its place.
    let folder = Folder::new("treeless submodule");
    repository(&folder.0, "submodule");
    leave(&folder.0, "file", "remote.origin.promisor true");
    for command in ["git switch file", "git checkout file"] {
        assert!(ask(&folder.0, command).is_some(), "{command}");
    }
}

#[test]
fn git_answers_the_guard_in_one_language() {
    let folder = Folder::new("language");
    let programs = Folder::new("speaking");
    // Stands for a git that is translated, which the one here may not be.
    let speaks = "case \"$*\" in *--dry-run*) ;; *) exit 0;; esac\n\
                  [ \"$LC_ALL\" = C ] && echo 'Would remove x' || echo 'Würde x löschen'\n";
    program(&programs.0, speaks);
    let input = input("git clean -f", &folder.0, false).to_string();
    let output = guard_on(&input, |engine| {
        engine.env("PATH", &programs.0).env("LC_ALL", "de_DE.UTF-8");
    });
    let (_, reason) = answer(&output).unwrap();
    assert!(reason.contains("does not track: \"x\""), "{reason}");
}

#[test]
fn an_inherited_way_to_match_paths_can_be_turned_off_in_the_command() {
    let folder = Folder::new("inherited");
    repository(&folder.0, "unstaged");
    let command = r#"git --no-literal-pathspecs checkout "*.txt""#;
    let input = input(command, &folder.0, false).to_string();
    let output = guard_on(&input, |engine| {
        engine.env("GIT_LITERAL_PATHSPECS", "1");
    });
    assert_eq!(answer(&output).unwrap().0, "ask");
}

#[test]
fn the_question_names_the_commits_stashes_and_worktrees_that_would_go() {
    let question = |folder: &Folder, command| {
        let (_, reason) = ask(&folder.0, command).unwrap();
        // The short names of the commits differ in every run.
        let mut words: Vec<_> = reason.split(' ').collect();
        words.retain(|word| {
            let name = word.trim_start_matches('"');
            name.len() < 7 || !name.chars().all(|letter| letter.is_ascii_hexdigit())
        });
        words.join(" ")
    };
    let folder = Folder::new("branches named");
    repository(&folder.0, "branches");
    let lost = "that no other branch, branch of a remote or tag has";
    let of = |branch: &str| format!("1 commit of \"{branch}\" {lost}: ");
    for (command, expected) in [
        ("git branch -D topic", format!("`git branch -D` would lose {}topic\".", of("topic"))),
        (
            "git switch -C topic main",
            format!("`git switch -C` would lose {}topic\".", of("topic")),
        ),
        (
            "git checkout topic && git reset --hard main",
            format!("`git reset --hard` would lose {}topic\".", of("topic")),
        ),
        (
            "git merge topic; git branch -D topic",
            format!(
                "Bonsai's guard cannot tell whether this would lose {}topic\": an earlier part of the command may fail.",
                of("topic")
            ),
        ),
        (
            "git checkout shared && git commit --amend",
            "`git commit --amend` would replace a commit that a remote already has: shared\".".to_owned(),
        ),
        (
            "git gc --prune=now",
            "`git gc --prune=now` would destroy the commits and files that no branch, tag or reflog entry reaches, \
             which git could still bring back."
                .to_owned(),
        ),
    ] {
        assert_eq!(question(&folder, command), expected, "{command}");
    }

    // Each with the branch that loses it, or both when they stand at the same one.
    let several = question(&folder, "git branch -D twin topic twin-too");
    let both = "1 commit of \"twin\", \"twin-too\"";
    let expected = format!(
        "`git branch -D` would lose {}topic\". `git branch -D` would lose {both} {lost}: twin\".",
        of("topic")
    );
    assert_eq!(several, expected);
    let mirrored = question(&folder, "git push --mirror && git branch -D topic");
    assert!(!mirrored.contains("git branch -D"), "{mirrored}");
    let nowhere = question(
        &folder,
        "git push --delete origin topic && git branch -D topic",
    );
    assert!(nowhere.contains("`git branch -D` would lose"), "{nowhere}");
    // What the remote had is the last copy but one.
    let last = "`git branch -D` would lose 1 commit of \"shared\"";
    for command in [
        "git push origin --delete shared && git branch -D shared",
        "git push origin :shared && git branch -D shared",
        "git push origin +:refs/heads/shared && git branch -D shared",
    ] {
        let both = question(&folder, command);
        assert!(both.contains("would delete \"shared\""), "{both}");
        assert!(both.contains(last), "{both}");
    }
    let hidden = question(
        &folder,
        "git push origin --delete \"$BRANCH\" && git branch -D shared",
    );
    assert!(
        hidden.contains("may change which branches there are"),
        "{hidden}"
    );
    let another = question(
        &folder,
        "git push origin --delete main && git branch -D shared",
    );
    assert!(!another.contains("git branch -D"), "{another}");
    // It may be merged into the branch that the command goes back to.
    for (command, unsure) in [
        (
            "git checkout -b wip && git commit -m wip && git switch - && git merge wip && git branch -D wip",
            true,
        ),
        (
            "git checkout topic && git switch - && git merge topic && git branch -D topic",
            true,
        ),
        (
            "git checkout -b wip && git commit -m wip && git switch - && git branch -D wip",
            false,
        ),
    ] {
        let loses = question(&folder, command);
        let why = "may change which branch `HEAD` is on";
        assert_eq!(loses.contains(why), unsure, "{loses}");
    }

    let folder = Folder::new("rewritten named");
    repository(&folder.0, "rewritten");
    let gone = "1 commit would go that no other branch there has: first\".";
    for (command, expected) in [
        (
            "git push --force",
            format!(
                "`git push --force` would overwrite \"topic\" on the remote \"origin\", whatever is there by now. As this \
                 clone last saw it, {gone}"
            ),
        ),
        (
            "git commit --allow-empty -m more && git reset --hard HEAD~1",
            "`git reset --hard` would lose a commit that an earlier part of the command makes.".to_owned(),
        ),
        (
            "git reset --hard HEAD~1 && git clean -fd",
            format!("`git reset --hard` would lose {}again\".", of("topic")),
        ),
        (
            "git push origin :topic",
            format!(
                "`git push --delete` would delete \"topic\" on the remote \"origin\", whatever is there by now. As this \
                 clone last saw it, {gone}"
            ),
        ),
        (
            "git push -f origin main",
            "`git push --force` would overwrite \"main\" on the remote \"origin\", whatever is there by now. As this \
             clone last saw it, no commit would go."
                .to_owned(),
        ),
        (
            "git push -f origin other",
            "`git push --force` would overwrite \"other\" on the remote \"origin\", whatever is there by now. This clone \
             has not seen it there."
                .to_owned(),
        ),
        (
            "git push --mirror backup",
            "`git push --mirror` would overwrite what is on the remote \"backup\", whatever is there by now. The guard \
             cannot tell which commits would go: it may reach any branch."
                .to_owned(),
        ),
        (
            "git push --force-with-lease",
            "`git push --force-with-lease` would take 1 commit from \"topic\" on the remote \"origin\" that no other \
             branch there has: first\"."
                .to_owned(),
        ),
        (
            "git fetch && git push --force-with-lease",
            "Bonsai's guard cannot tell whether this would take commits from \"topic\" on the remote \"origin\" that \
             nobody has looked at: an earlier part of the command fetches commits."
                .to_owned(),
        ),
    ] {
        assert_eq!(question(&folder, command), expected, "{command}");
    }

    let folder = Folder::new("behind named");
    repository(&folder.0, "behind");
    assert_eq!(
        question(&folder, "git rebase main"),
        "`git rebase` would replace 1 commit that a remote already has: first\"."
    );

    let folder = Folder::new("stash with a new name");
    repository(&folder.0, "clean");
    git(&folder.0, "mv a.txt moved.txt");
    git(&folder.0, "stash -q");
    let moved = question(&folder, "git stash drop");
    assert!(
        moved.ends_with("with changes to \"a.txt\", \"moved.txt\"."),
        "{moved}"
    );

    let folder = Folder::new("stash named");
    repository(&folder.0, "stash");
    let drop = question(&folder, "git stash drop");
    assert!(
        drop.starts_with("`git stash drop` would destroy the stash \"WIP on main:"),
        "{drop}"
    );
    assert!(drop.ends_with("with changes to \"a.txt\"."), "{drop}");
    fs::write(folder.0.join("b.txt"), "work\n").unwrap();
    git(&folder.0, "stash push -q -m second");
    assert!(question(&folder, "git stash clear").starts_with(
        "`git stash clear` would destroy 2 stashes: \"On main: second\", \"WIP on main:"
    ));
    // The second one is on top when the first is gone.
    let both = question(&folder, "git stash drop && git stash drop");
    let second = "\"On main: second\" with changes to \"b.txt\". `git stash drop` would destroy the stash \"WIP on main:";
    assert!(both.contains(second), "{both}");
    let next = question(
        &folder,
        "git stash apply && git stash drop && git stash drop",
    );
    assert!(next.contains("the stash \"WIP on main:"), "{next}");
    let kept = question(
        &folder,
        "git stash apply 1 && git stash drop && git stash drop",
    );
    assert!(
        kept.ends_with("\"On main: second\" with changes to \"b.txt\"."),
        "{kept}"
    );
    let other = question(&folder, "git stash apply 1 && git stash clear");
    assert!(other.contains("the stash \"On main: second\""), "{other}");
    let all = question(&folder, "git stash clear && git stash drop");
    assert!(
        !all.contains("cannot tell") && !all.contains("git stash drop"),
        "{all}"
    );

    let folder = Folder::new("worktrees named");
    repository(&folder.0, "worktrees");
    for (command, expected) in [
        (
            "git worktree remove wt/ignored",
            "destroy files git ignores: \"node_modules/\", \"x.log\" in the worktree \"wt/ignored\".".to_owned(),
        ),
        (
            "git worktree remove --force wt/changed",
            "destroy uncommitted changes to \"a.txt\" in the worktree \"wt/changed\".".to_owned(),
        ),
        (
            "git worktree remove wt/detached",
            format!("lose 1 commit of the worktree \"wt/detached\" {lost}: detached\"."),
        ),
        (
            "git worktree remove gone",
            format!("lose 1 commit of the worktree \"gone\" {lost}: gone\"."),
        ),
        (
            "git worktree remove wt/rebasing",
            "destroy the rebase that is in progress in the worktree \"wt/rebasing\", with any change that git put aside \
             for it."
                .to_owned(),
        ),
    ] {
        let expected = format!("`git worktree remove` would {expected}");
        assert_eq!(question(&folder, command), expected, "{command}");
    }
    // No branch loses it.
    let (_, reason) = ask(&folder.0.join("wt/detached"), "git reset --hard main").unwrap();
    assert!(
        reason.contains("would lose 1 commit that no other branch"),
        "{reason}"
    );
}

#[test]
fn the_output_stays_whole_and_within_its_budget() {
    let folder = Folder::new("cap");
    repository(&folder.0, "clean");
    // Each of these characters takes eight in the question, and nine in its JSON.
    let name = |start: &str| format!("{start}{}", "\u{202e}".repeat(40));
    for number in 0..6 {
        fs::write(folder.0.join(name(&format!("tracked{number}"))), "x\n").unwrap();
    }
    git(&folder.0, "add .");
    git(&folder.0, "commit -q -m odd");
    for number in 0..6 {
        fs::write(folder.0.join(name(&format!("tracked{number}"))), "work\n").unwrap();
        fs::write(folder.0.join(name(&format!("new{number}"))), "work\n").unwrap();
    }
    let output = |command: &str| {
        let output = guard_on(&input(command, &folder.0, false).to_string(), |_| {});
        let length = String::from_utf8(output.stdout.clone())
            .unwrap()
            .chars()
            .count();
        assert!(length < 5_000, "{length} characters");
        let (decision, reason) = answer(&output).unwrap();
        assert_eq!(decision, "ask");
        reason
    };
    let few = output("git reset --hard; git checkout .; git clean -fd");
    assert!(
        few.starts_with("`git reset --hard` would destroy uncommitted changes to \"tracked0"),
        "{few}"
    );
    let all_but = |number| format!("git checkout -- . ':!tracked{number}*'; ");
    let more = output(
        &((0..6).map(all_but).collect::<String>()
            + "git restore .; git clean -fd; git checkout -f; git reset --hard"),
    );
    assert!(more.contains(" There is no room for "), "{more}");
    assert!(more.ends_with(" more of what it would do."), "{more}");

    // Many branches at one commit are one reason, which nothing else shortens.
    git(&folder.0, "stash -q");
    let names = (0..8).map(|number| format!("{number:x>90}"));
    let names = Vec::from_iter(names).join(" ");
    git(&folder.0, "checkout -q --detach");
    git(&folder.0, "commit -q --allow-empty -m theirs");
    for name in names.split(' ') {
        git(&folder.0, &format!("branch {name}"));
    }
    git(&folder.0, "checkout -q main");
    let many = output(&format!("git branch -D {names}"));
    assert!(many.contains(" and 3 more that no other"), "{many}");
}
