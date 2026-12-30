#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod cli;
mod clipboard;
mod data;
mod generator;
#[cfg(target_os = "windows")]
mod gui;
mod langs;
mod poem;
mod rng;
#[cfg(target_os = "windows")]
mod settings;
mod smart;

fn main() {
    let code = match cli::try_run_cli() {
        #[cfg(target_os = "windows")]
        cli::CliAction::LaunchGui { minimized } => gui::run_gui(minimized),
        #[cfg(not(target_os = "windows"))]
        cli::CliAction::LaunchGui { .. } => 0,
        cli::CliAction::Handled(code) => code,
    };
    if code != 0 {
        std::process::exit(code);
    }
}
