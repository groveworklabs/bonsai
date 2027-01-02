use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use std::process::ExitCode;
use std::time::Duration;

/// How long the helper server goes on with no request and no poll before it stops.
const IDLE: Duration = Duration::from_secs(5 * 60);

fn main() -> ExitCode {
    // `args_os`, because `args` panics on an argument that is not UTF-8.
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [verb] if verb == "health" => {
            // Session start sets a variable, because an earlier engine would stop at a verb or an argument it does not know.
            let asked = std::env::var_os("BONSAI_IN_PROGRESS").is_some();
            let progress = asked.then(bonsai::in_progress).flatten();
            let health = [bonsai::health()].into_iter().chain(progress);
            print(&health.collect::<Vec<_>>().join(" "))
        }
        [verb] if verb == "guard" => match bonsai::guard(std::io::stdin()) {
            Some(answer) => print(&answer),
            None => ExitCode::SUCCESS,
        },
        [verb, origin]
            if verb == "serve"
                && let Some(origin) = bonsai::origin(origin) =>
        {
            bonsai::serve(origin, IDLE, print).unwrap_or_else(|error| {
                complain(&format!("cannot start the helper server: {error}"))
            })
        }
        _ => {
            eprintln!("usage: bonsai guard | health | serve <origin>");
            ExitCode::from(2)
        }
    }
}

/// Writes a piece of output and a newline. Nothing else in the engine writes to standard output. The helper server prints
/// a line when it starts and one for each post; every other verb prints once.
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
        Err(error) => complain(&format!("cannot write to standard output: {error}")),
    }
}

fn complain(problem: &str) -> ExitCode {
    // Not `eprintln!`, which panics when standard error is closed too.
    let _ = writeln!(std::io::stderr(), "bonsai: {problem}");
    ExitCode::FAILURE
}
