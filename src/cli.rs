use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "semac", version, about = "A peer-to-peer messaging application")]
pub struct CLI {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create or join a chat room
    Room {
        #[command(subcommand)]
        action: RoomCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum RoomCommands {
    /// Create a chat room
    Create,
    /// Join a chat room with the room's key
    Join {
        key: String,
    },
}
