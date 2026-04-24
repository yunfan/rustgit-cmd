mod cli;
use std::fs;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Init { path } => {
            println!("Initializing git repository at {} with {:?} storage", path, cli.storage);
            
            let repo_result = match cli.storage {
                cli::StorageType::Memory => Ok(rustgit::Repository::new()),
                cli::StorageType::Disk => rustgit::Repository::init_disk(path),
                cli::StorageType::Kv => Ok(rustgit::Repository::init_kv()),
            };
            
            match repo_result {
                Ok(_) => println!("Repository initialized successfully."),
                Err(_) => eprintln!("Failed to initialize repository."),
            }
        }
        Commands::Add { files } => {
            let mut repo = match cli.storage {
                cli::StorageType::Memory => {
                    eprintln!("Cannot modify a memory repository via separate commands.");
                    std::process::exit(1);
                }
                cli::StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
                    eprintln!("Failed to open disk repository. Did you run `rgit init`?");
                    std::process::exit(1);
                }),
                cli::StorageType::Kv => {
                    eprintln!("KV storage persistence is experimental.");
                    std::process::exit(1);
                }
            };

            // Use a temporary file to track staged files between processes
            let index_path = std::path::Path::new(".git/rustgit_index.txt");
            let mut index_file = std::fs::OpenOptions::new().create(true).append(true).open(index_path).unwrap();

            for file in files {
                match fs::read(&file) {
                    Ok(data) => {
                        use std::io::Write;
                        if let Err(e) = repo.stage(&file, Some((data, rustgit::FileType::RegularFile))) {
                            eprintln!("Failed to validate file {}: {:?}", file, e);
                        } else {
                            writeln!(index_file, "{}", file).unwrap();
                            println!("Added {}", file);
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to read file {}: {}", file, e);
                    }
                }
            }
        }
        Commands::Commit { message } => {
            let mut repo = match cli.storage {
                cli::StorageType::Memory => {
                    eprintln!("Cannot modify a memory repository via separate commands.");
                    std::process::exit(1);
                }
                cli::StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
                    eprintln!("Failed to open disk repository. Did you run `rgit init`?");
                    std::process::exit(1);
                }),
                cli::StorageType::Kv => {
                    eprintln!("KV storage persistence is experimental.");
                    std::process::exit(1);
                }
            };

            // Re-stage files from the tracking index
            let index_path = std::path::Path::new(".git/rustgit_index.txt");
            if index_path.exists() {
                if let Ok(content) = fs::read_to_string(index_path) {
                    for file in content.lines() {
                        if let Ok(data) = fs::read(file) {
                            let _ = repo.stage(file, Some((data, rustgit::FileType::RegularFile)));
                        }
                    }
                }
                let _ = fs::remove_file(index_path);
            }

            // Using placeholder author and committer
            let author = ("rgit_user", "rgit@localhost");
            let committer = ("rgit_user", "rgit@localhost");

            match repo.commit(&message, author, committer, None) {
                Ok(hash) => {
                    let hash_hex = hash.to_string(); // Hex string format
                    
                    // Update master branch ref so native git recognizes it
                    let refs_path = std::path::Path::new(".git/refs/heads/master");
                    if let Ok(mut f) = std::fs::File::create(refs_path) {
                        use std::io::Write;
                        writeln!(f, "{}", hash_hex).unwrap();
                    }

                    println!("[master {}] {}", hash_hex, message);
                }
                Err(e) => {
                    eprintln!("Failed to commit: {:?}", e);
                    std::process::exit(1);
                }
            }
        }
        Commands::Clone { url, path } => {
            let target = path.as_deref().unwrap_or("default_dir");
            println!("Cloning {} into {}", url, target);
        }
    }
}
