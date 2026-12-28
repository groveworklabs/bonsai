use std::fs::File;
use std::process::{Command, Output, Stdio};

fn bonsai(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bonsai"))
        .args(args)
        .output()
        .expect("the built binary runs")
}

fn assert_usage_error(args: &[&str]) {
    let output = bonsai(args);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("usage: bonsai "), "{stderr}");
    assert_eq!(stderr.lines().count(), 1);
}

fn assert_failed_write(stdout: impl Into<Stdio>) {
    let output = Command::new(env!("CARGO_BIN_EXE_bonsai"))
        .arg("health")
        .stdout(stdout)
        .stderr(Stdio::piped())
        .output()
        .expect("the built binary runs");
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
    let (reader, writer) = std::io::pipe().unwrap();
    // Closed before the engine starts, so its first write always fails.
    drop(reader);
    assert_failed_write(writer);
}

#[test]
fn read_only_standard_output_is_a_quiet_failure() {
    assert_failed_write(File::open("/dev/null").unwrap());
}
