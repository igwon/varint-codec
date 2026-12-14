//! Command line wrapper around the varint codec.

mod cli;
mod codec;

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use cli::{exit, CliError};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match cli::run(&args) {
        Ok(text) => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            match writeln!(handle, "{}", text) {
                Ok(()) => ExitCode::from(exit::OK),
                Err(_) => ExitCode::from(exit::BAD_INPUT),
            }
        }
        Err(error) => {
            eprintln!("varint: {}", error);
            if matches!(error, CliError::Usage(_)) {
                eprint!("{}", cli::USAGE);
                ExitCode::from(exit::BAD_USAGE)
            } else {
                ExitCode::from(exit::BAD_INPUT)
            }
        }
    }
}
