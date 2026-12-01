use std::env;
use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

pub fn run<T: Display>(
    bin_name: &str,
    default_input: &str,
    solve: impl FnOnce(&str) -> Option<T>,
) -> ExitCode {
    let mut args = env::args_os().skip(1);
    let input_path = args.next();
    let usage = format!("Usage: cargo run --bin {bin_name} -- [input-file]");

    if args.next().is_some() {
        eprintln!("{usage}");
        return ExitCode::FAILURE;
    }
    if input_path
        .as_deref()
        .is_some_and(|arg| arg == "--help" || arg == "-h")
    {
        println!("{usage}");
        return ExitCode::SUCCESS;
    }

    let input_path = input_path.map_or_else(|| PathBuf::from(default_input), PathBuf::from);
    let input = match fs::read_to_string(&input_path) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("Could not read {}: {error}", input_path.display());
            return ExitCode::FAILURE;
        }
    };

    match solve(&input) {
        Some(answer) => println!("{answer}"),
        None => println!("pending"),
    }
    ExitCode::SUCCESS
}
