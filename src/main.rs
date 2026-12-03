// A release build on Windows is a GUI program: no console window.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

use equilauncher::Launcher;

fn main() -> ExitCode {
    // Plugins go between `new` and `run`, one `.plugin(..)` each; their hooks
    // run in this order. See README.md, "Plugins".
    Launcher::new(equilauncher::project!()).run()
}
