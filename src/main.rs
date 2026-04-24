mod cli;
mod commands;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Init { path } => {
            commands::init::execute(path, &cli.storage);
        }
        Commands::Add { files } => {
            commands::add::execute(files, &cli.storage);
        }
        Commands::Commit { message } => {
            commands::commit::execute(message, &cli.storage);
        }
        Commands::Clone { url, path } => {
            commands::clone::execute(url, path);
        }
        Commands::Log => {
            commands::log::execute(&cli.storage);
        }
        Commands::Status => {
            commands::status::execute(&cli.storage);
        }
    }
}
