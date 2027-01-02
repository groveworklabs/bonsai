use std::fs::File;
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;

#[path = "cli/guard.rs"]
mod guard;
#[path = "cli/progress.rs"]
mod progress;
#[path = "cli/server.rs"]
mod server;

// A child spawned on another thread briefly inherits a pipe's reader, which keeps the pipe open.
static SPAWN: Mutex<()> = Mutex::new(());

fn engine(args: &[&str]) -> Command {
    let mut engine = Command::new(env!("CARGO_BIN_EXE_bonsai"));
    engine.args(args);
    engine
}

/// Runs a command with the standard output and error that `streams` makes while the lock is held.
fn run(command: &mut Command, streams: impl FnOnce() -> (Stdio, Stdio)) -> Output {
    let guard = SPAWN.lock().unwrap();
    let (stdout, stderr) = streams();
    let child = command
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .expect("the program runs");
    drop(guard);
    child.wait_with_output().unwrap()
}

fn bonsai(args: &[&str]) -> Output {
    run(&mut engine(args), || (Stdio::piped(), Stdio::piped()))
}

/// A pipe whose reader is closed before the engine starts, so every write to it fails.
fn closed_pipe() -> Stdio {
    let (_, writer) = std::io::pipe().unwrap();
    writer.into()
}

fn assert_usage_error(args: &[&str]) {
    let output = bonsai(args);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("usage: bonsai "), "{stderr}");
    assert_eq!(stderr.lines().count(), 1);
}

fn assert_failed_write(args: &[&str], stdout: impl FnOnce() -> Stdio) {
    let output = run(&mut engine(args), || (stdout(), Stdio::piped()));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.starts_with("bonsai: cannot write to standard output: "),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
}

#[test]
fn health_reports_version_and_platform() {
    let output = bonsai(&["health"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "bonsai {} {}-{}\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    );
}

#[test]
fn unknown_verb_is_a_usage_error() {
    assert_usage_error(&["prune"]);
}

#[test]
fn argument_after_the_verb_is_a_usage_error() {
    assert_usage_error(&["health", "extra"]);
}

#[test]
fn no_verb_is_a_usage_error() {
    assert_usage_error(&[]);
}

#[test]
fn closed_pipe_is_a_quiet_failure() {
    assert_failed_write(&["health"], closed_pipe);
}

#[test]
fn read_only_standard_output_is_a_quiet_failure() {
    assert_failed_write(&["health"], || File::open("/dev/null").unwrap().into());
}

#[test]
fn closed_standard_error_does_not_change_the_exit_code() {
    let output = run(&mut engine(&["health"]), || (closed_pipe(), closed_pipe()));
    assert_eq!(output.status.code(), Some(1));
}
