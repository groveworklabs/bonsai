//! Holds the guard to `engine/guard-list.md`. Every repository here is made for one test, in a temporary folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// A temporary folder, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("bonsai guard {}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn piped() -> (Stdio, Stdio) {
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

fn git(folder: &Path, arguments: &str) -> String {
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
        "unstaged" => write("a.txt", "work\n"),
        "staged" => {
            write("a.txt", "work\n");
            git(folder, "add a.txt");
        }
        "untracked" => write("new.txt", "work\n"),
        "untracked folder" => {
            fs::create_dir(folder.join("fresh")).unwrap();
            write("fresh/d.txt", "work\n");
        }
        "ignored" => write("x.log", "work\n"),
        "stash" => {
            write("a.txt", "work\n");
            git(folder, "stash -q");
        }
        "broken" => write(".git/HEAD", "nothing git knows\n"),
        _ => panic!("the list names a state no test makes: {state}"),
    }
    inside
}

/// Runs the guard on a hook's input, from a file so that nothing waits on a pipe.
fn guard_on(folder: &Path, input: &str, change: impl FnOnce(&mut Command)) -> Output {
    let file = folder.with_extension("input");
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
    answer(&guard_on(folder, &input, |_| {}))
}

/// Runs the guard on one row of the list, and says what is wrong with its answer.
fn check(number: usize, row: &str) -> Option<String> {
    let cells = row.strip_suffix(" |").unwrap().rsplitn(4, " | ");
    let [expected, by, state, command] = cells.collect::<Vec<_>>().try_into().unwrap();
    let command = command.strip_prefix("| ").unwrap();
    // A command that holds a backquote stands between two of them and spaces.
    let command = match command.strip_prefix("``") {
        Some(command) => command.strip_suffix(" ``").unwrap(),
        None => command.trim_matches('`'),
    };
    let command = command.replace("\\|", "|").replace('⏎', "\n");
    let subagent = match by {
        "main" => false,
        "subagent" => true,
        _ => panic!("nobody the guard knows: {by}"),
    };

    let folder = Folder::new(&format!("list-{number}"));
    let inside = repository(&folder.0, state);
    let status = || match state {
        "outside" | "broken" => String::new(),
        _ => git(&folder.0, "status --porcelain --ignored") + &git(&folder.0, "stash list"),
    };
    let before = status();
    let input = input(&command, &inside, subagent).to_string();
    let answer = answer(&guard_on(&folder.0, &input, |_| {}));
    assert_eq!(status(), before, "the guard changed something: {row}");
    let given = answer.as_ref().map_or("nothing", |(decision, _)| decision);
    (given != expected).then(|| format!("{row}\n    the guard answered {answer:?}"))
}

#[test]
fn every_command_on_the_list_gets_its_answer() {
    let (_, table) = include_str!("../../guard-list.md")
        .split_once("| Command | State | Run by | Answer |\n")
        .unwrap();
    let rows: Vec<_> = table.lines().skip(1).enumerate().collect();
    assert!(rows.len() > 100, "the table was not read");
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = rows
            .chunks(rows.len().div_ceil(8))
            .map(|part| {
                scope.spawn(|| {
                    let wrong = part.iter().filter_map(|(number, row)| check(*number, row));
                    wrong.collect::<Vec<_>>()
                })
            })
            .collect();
        let parts = parts.into_iter().flat_map(|part| part.join().unwrap());
        parts.collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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
        "`git reset --hard` would destroy uncommitted changes to a.txt, b.txt."
    );
    assert_eq!(
        question("git checkout -- a.txt"),
        "`git checkout -- <paths>` would destroy uncommitted changes to a.txt."
    );
    assert_eq!(
        question("git add . && git reset --hard"),
        "`git reset --hard` would destroy uncommitted changes to a.txt, b.txt, \
         and files git does not track: 1, 2, 3, 4, 5?\"6 and 1 more."
    );
    let both = question("git reset --hard && git clean -f");
    assert!(both.contains("`git reset --hard` would destroy uncommitted changes to a.txt, b.txt."));
    assert!(both.contains("`git clean` would destroy files git does not track: "));
    assert!(both.contains("1, 2, 3, 4"), "{both}");
}

#[test]
fn an_input_with_no_command_gets_no_answer() {
    let folder = Folder::new("inputs");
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
        let output = guard_on(&folder.0, input, |_| {});
        assert_eq!(answer(&output), None, "{input:.60}");
    }
}

#[test]
fn what_the_guard_cannot_read_is_asked_about() {
    let folder = Folder::new("unread");
    repository(&folder.0, "clean");
    let decision = |input: &str| answer(&guard_on(&folder.0, input, |_| {})).unwrap();

    let long = format!("git status # {}", "x".repeat(5 << 20));
    let (oversized, reason) = decision(&input(&long, &folder.0, false).to_string());
    assert_eq!(oversized, "ask");
    assert!(reason.contains("too long"), "{reason}");

    for deep in ["$(", "`", "\"$(", "${a:-", "<(", "eval "] {
        let deep = deep.repeat(100_000);
        // A backquote closes the one before it, so these do not nest.
        let expected = if deep.starts_with('`') {
            None
        } else {
            Some("ask")
        };
        let given = ask(&folder.0, &deep).map(|(decision, _)| decision);
        assert_eq!(given.as_deref(), expected, "{deep:.10}");
    }

    let no_folder = r#"{"tool_input": {"command": "git reset --hard"}}"#;
    assert_eq!(decision(no_folder).0, "ask");
    let gone = input("git reset --hard", &folder.0.join("gone"), false);
    assert_eq!(decision(&gone.to_string()).0, "ask");
}

#[test]
fn a_missing_or_slow_git_is_asked_about_in_time() {
    use std::os::unix::fs::PermissionsExt;

    let folder = Folder::new("git");
    repository(&folder.0, "clean");
    let programs = Folder::new("programs");
    let listed = input("git reset --hard", &folder.0, false).to_string();
    let harmless = input("git status", &folder.0, false).to_string();
    let with_programs = |input: &str| {
        let start = Instant::now();
        let output = guard_on(&folder.0, input, |engine| {
            engine.env("PATH", &programs.0);
        });
        assert!(start.elapsed() < Duration::from_millis(1950), "{input}");
        answer(&output).map(|(decision, _)| decision)
    };

    assert_eq!(with_programs(&listed).as_deref(), Some("ask"), "no git");
    assert_eq!(with_programs(&harmless), None, "no git");

    // Its child keeps the pipe open after it is killed.
    let slow = programs.0.join("git");
    fs::write(&slow, "#!/bin/sh\n/bin/sleep 4\necho /\n").unwrap();
    fs::set_permissions(&slow, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(with_programs(&listed).as_deref(), Some("ask"), "slow git");
    assert_eq!(with_programs(&harmless), None, "slow git");
}

#[test]
fn a_setting_that_drops_the_need_for_force_is_read() {
    let folder = Folder::new("force");
    repository(&folder.0, "untracked");
    assert_eq!(ask(&folder.0, "git clean -d"), None);
    git(&folder.0, "config clean.requireForce false");
    assert!(ask(&folder.0, "git clean -d").is_some());
}
