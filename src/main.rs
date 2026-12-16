mod cli;

use clap::Parser;
use cli::{CLI, Commands, RoomCommands};

fn main() {
    let args = CLI::parse();

    match args.command {
        Commands::Room { action } => match action {
            RoomCommands::Create => {
                println!("Creating room...");
            }
            RoomCommands::Join { key } => {
                println!("Joining room with key: {key}");
            }
        },
    }
}
