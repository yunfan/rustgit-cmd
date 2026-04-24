use std::fs;
use crate::cli::StorageType;

pub fn execute(files: &Vec<String>, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    let mut staged_files = String::new();
    if let Some(content) = repo.read_index() {
        staged_files.push_str(&content);
    }

    for file in files {
        match fs::read(file) {
            Ok(data) => {
                if let Err(e) = repo.stage(file, Some((data, rustgit::FileType::RegularFile))) {
                    eprintln!("Failed to validate file {}: {:?}", file, e);
                } else {
                    staged_files.push_str(file);
                    staged_files.push('\n');
                    println!("Added {}", file);
                }
            }
            Err(e) => {
                eprintln!("Failed to read file {}: {}", file, e);
            }
        }
    }

    if let Err(e) = repo.write_index(&staged_files) {
        eprintln!("Failed to write index: {:?}", e);
    }
}
