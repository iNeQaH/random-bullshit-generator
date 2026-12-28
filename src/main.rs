#![windows_subsystem = "windows"]

mod cli;
mod clipboard;
mod data;
mod generator;
mod gui;
mod langs;
mod poem;
mod rng;
mod settings;

fn main() {
    let code = match cli::try_run_cli() {
        cli::CliAction::LaunchGui { minimized } => gui::run_gui(minimized),
        cli::CliAction::Handled(code) => code,
    };
    if code != 0 {
        std::process::exit(code);
    }
}
