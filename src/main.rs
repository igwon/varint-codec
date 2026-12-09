//! Command line wrapper around the varint codec.

mod cli;
mod codec;

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match cli::run(&args) {
        Ok(text) => println!("{}", text),
        Err(error) => {
            eprintln!("varint: {}", error);
            process::exit(1);
        }
    }
}
