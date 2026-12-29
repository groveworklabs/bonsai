use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use std::process::ExitCode;

fn main() -> ExitCode {
    // `args_os`, because `args` panics on an argument that is not UTF-8.
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [verb] if verb == "health" => print(&bonsai::health()),
        [verb] if verb == "guard" => match bonsai::guard(std::io::stdin()) {
            Some(answer) => print(&answer),
            None => ExitCode::SUCCESS,
        },
        _ => {
            eprintln!("usage: bonsai guard | health");
            ExitCode::from(2)
        }
    }
}

/// Writes a verb's whole output and a newline. Every verb prints through this, once, and nothing
/// else in the engine writes to standard output.
///
/// A failed write exits 1, never 2: from a hook, 2 blocks the command or keeps the agent going.
#[expect(clippy::disallowed_methods)]
fn print(output: &str) -> ExitCode {
    // A `File`, because `Stdout` reports a write to a bad descriptor as done.
    let written = std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .and_then(|stdout| File::from(stdout).write_all(format!("{output}\n").as_bytes()));
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Not `eprintln!`, which panics when standard error is closed too.
            let _ = writeln!(
                std::io::stderr(),
                "bonsai: cannot write to standard output: {error}"
            );
            ExitCode::FAILURE
        }
    }
}
