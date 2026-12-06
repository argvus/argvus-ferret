//! Process helpers of the Ferret executable: the failure that ends a run, the
//! `exec` replacement and the executable check.

use std::fmt;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, ExitCode};

/// Status used when a program cannot be started, the same status the shell
/// `exec` reports.
const EXEC_FAILED_CODE: u8 = 126;

/// Prefix of every error message. Users start Ferret as `argvus ferret`.
const MESSAGE_PREFIX: &str = "argvus ferret";

/// Ends the run with a message on stderr and an exit status.
#[derive(Debug)]
pub struct Failure {
  message: String,
  code: u8,
}

/// The result of a run.
pub type Outcome = Result<ExitCode, Failure>;

impl Failure {
  /// An error printed as `argvus ferret: <message>` with status 1.
  pub fn new(message: impl fmt::Display) -> Self {
    Self::with_code(message, 1)
  }

  /// An error with its own exit status, printed as `argvus ferret: <message>`.
  pub fn with_code(message: impl fmt::Display, code: u8) -> Self {
    Self {
      message: format!("{MESSAGE_PREFIX}: {message}"),
      code,
    }
  }

  /// The message printed on stderr.
  pub fn message(&self) -> &str {
    &self.message
  }

  /// The exit status of the process.
  pub fn code(&self) -> u8 {
    self.code
  }
}

/// Replaces this process with `command`. It returns only when the program cannot
/// be started, so the caller gets the failure to report.
pub fn replace_process(command: &mut Command) -> Failure {
  let program = command.get_program().to_string_lossy().into_owned();
  let error = command.exec();
  Failure::with_code(format!("cannot run {program}: {error}"), EXEC_FAILED_CODE)
}

/// Whether `path` is a regular file with at least one execute bit set.
pub fn is_executable(path: &Path) -> bool {
  fs::metadata(path)
    .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}
