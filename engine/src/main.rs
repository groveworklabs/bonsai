use std::process::ExitCode;

fn main() -> ExitCode {
    // `args_os`, because `args` panics on an argument that is not UTF-8.
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [verb] if verb == "health" => {
            println!("{}", bonsai::health());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: bonsai health");
            ExitCode::from(2)
        }
    }
}
