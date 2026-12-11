//! Minimal command-line interface for the Uad Shadow Hills Mastering Compressor helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Uad Shadow Hills Mastering Compressor v1.1.23 - Windows helper\n\
     \n\
     USAGE:\n\
         uad-shadow-hills-mastering-compressor-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Uad Shadow Hills Mastering Compressor\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Uad Shadow Hills Mastering Compressor and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
