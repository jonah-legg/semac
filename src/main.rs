mod cli;

use clap::Parser;
use cli::{CLI, Commands, RoomCommands};

#[path = "commands/room/create.rs"]
pub mod create;

#[path = "commands/room/join.rs"]
pub mod join;

fn main() {
    let args = CLI::parse();

    match args.command {
        Commands::Room { action } => match action {
            RoomCommands::Create => {
                match create::run() {
                    Ok(_) => (),
                    Err(e) => eprintln!("{e:?}")
                }
            }
            RoomCommands::Join { key } => {
                join::run(key);
            }
        },
    }
}
