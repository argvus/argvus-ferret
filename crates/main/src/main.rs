//! ARGVUS Ferret: coding agent that runs local models in the terminal.
//!
//! Installed as the private command `/usr/lib/argvus/commands/ferret` and started
//! through `argvus ferret`.

use std::ffi::OsString;
use std::process::ExitCode;

mod actions;
mod app;
mod exec;

fn main() -> ExitCode {
  let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
  match app::run(&arguments) {
    Ok(exit_code) => exit_code,
    Err(failure) => {
      eprintln!("{}", failure.message());
      ExitCode::from(failure.code())
    }
  }
}
