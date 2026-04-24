mod cli;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Init { path, storage } => {
            println!("Initializing git repository at {} with {} storage", path, storage);
            
            let repo_result = match storage.as_str() {
                "memory" => Ok(rustgit::Repository::new()),
                "disk" => rustgit::Repository::init_disk(path),
                "kv" => Ok(rustgit::Repository::init_kv()),
                _ => {
                    eprintln!("Unknown storage type: {}", storage);
                    std::process::exit(1);
                }
            };
            
            match repo_result {
                Ok(_) => println!("Repository initialized successfully."),
                Err(_) => eprintln!("Failed to initialize repository."),
            }
        }
        Commands::Clone { url, path } => {
            let target = path.as_deref().unwrap_or("default_dir");
            println!("Cloning {} into {}", url, target);
            // Here you'd call `rustgit::Repository::clone(...)` once async is fully set up if needed.
        }
    }
}
