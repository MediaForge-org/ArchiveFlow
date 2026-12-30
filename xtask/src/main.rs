//! Development tasks that need more than one cargo command.

mod extension;
mod package;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use extension::Mode;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "Usage: cargo xtask <task>

  app             Start the desktop app with the native host next to it
  extension       Build the extension for development into dist/development
  extension-release
                  Build the extension for release into dist/production
  check           Check format and lints and run all tests without a browser
  browser-tests   Test extension, native host and app server in Chromium
  package         Build all release artifacts into artifacts/";

fn main() -> ExitCode {
    let task = std::env::args().nth(1).unwrap_or_default();
    let result = match task.as_str() {
        "app" => app(),
        "extension" => extension::build(Mode::Development).map(drop),
        "extension-release" => extension::build(Mode::Release).map(drop),
        "check" => check(),
        "browser-tests" => browser_tests(),
        "package" => package::build(),
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn app() -> Result {
    cargo(&["build", "-p", "af-native-host"])?;
    cargo(&["run", "-p", "af-desktop"])
}

fn check() -> Result {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--",
        "-D",
        "warnings",
    ])?;
    cargo(&["test", "--workspace", "--locked"])
}

fn browser_tests() -> Result {
    extension::build(Mode::Release)?;
    cargo(&["build", "-p", "af-native-host"])?;
    cargo(&["build", "-p", "af-companion", "--example", "server"])?;
    cargo(&["test", "-p", "af-browser-tests", "--", "--ignored"])
}

fn root() -> PathBuf {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask.parent().expect("xtask lies in the workspace").into()
}

fn cargo(arguments: &[&str]) -> Result {
    let status = Command::new(env!("CARGO"))
        .args(arguments)
        .current_dir(root())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {} failed", arguments.join(" ")).into())
    }
}
