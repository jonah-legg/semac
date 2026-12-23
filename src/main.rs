mod cli;

use std::process::ExitCode;

use clap::Parser;
use cli::{Cli, Commands, RoomCommands};

#[path = "commands/room/create.rs"]
pub mod create;

#[path = "commands/room/join.rs"]
pub mod join;

fn main() -> ExitCode {
    let args = Cli::parse();

    match args.command {
        Commands::Room { action } => match action {
            RoomCommands::Create => {
                match create::run() {
                    Ok(_) => (),
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            RoomCommands::Join { key } => {
                join::run(key);
            }
        },
    }
    return ExitCode::SUCCESS;
}
