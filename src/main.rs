#![deny(unused_imports)]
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
        Commands::Branch { name, delete } => {
            commands::branch::execute(name, *delete, &cli.storage);
        }
        Commands::Tag { name, delete, annotate, message } => {
            commands::tag::execute(name, *delete, *annotate, message, &cli.storage);
        }
        Commands::Checkout { target, create } => {
            commands::checkout::execute(target, *create, &cli.storage);
        }
        Commands::Reset { target, soft, hard } => {
            commands::reset::execute(target, *soft, *hard, &cli.storage);
        }
        Commands::Merge { target } => {
            commands::merge::execute(target, &cli.storage);
        }
        Commands::Rm { files } => {
            commands::rm::execute(files, &cli.storage);
        }
        Commands::Diff => {
            commands::diff::execute(&cli.storage);
        }
        Commands::Stash { action, message } => {
            commands::stash::execute(action, message, &cli.storage);
        }
    }
}
