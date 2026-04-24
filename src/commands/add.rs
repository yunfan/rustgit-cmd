use std::fs;
use crate::cli::StorageType;

pub fn execute(files: &Vec<String>, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => {
            eprintln!("Cannot modify a memory repository via separate commands.");
            std::process::exit(1);
        }
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => {
            eprintln!("KV storage persistence is experimental.");
            std::process::exit(1);
        }
    };

    // Use a temporary file to track staged files between processes
    let index_path = std::path::Path::new(".git/rustgit_index.txt");
    let mut index_file = std::fs::OpenOptions::new().create(true).append(true).open(index_path).unwrap();

    for file in files {
        match fs::read(file) {
            Ok(data) => {
                use std::io::Write;
                if let Err(e) = repo.stage(file, Some((data, rustgit::FileType::RegularFile))) {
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
