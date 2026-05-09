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

    let ignore_manager = rustgit::ignore::IgnoreManager::new(".");

    let mut expanded_files = Vec::new();
    for file in files {
        collect_files(file, &mut expanded_files, &ignore_manager);
    }

    for file in expanded_files {
        match fs::read(&file) {
            Ok(data) => {
                if let Err(e) = repo.stage(&file, Some((data, rustgit::FileType::RegularFile))) {
                    eprintln!("Failed to validate file {}: {:?}", file, e);
                } else {
                    println!("Added {}", file);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // File deleted, stage the deletion
                if let Err(err) = repo.stage(&file, None) {
                    eprintln!("Failed to stage deletion for {}: {:?}", file, err);
                } else {
                    println!("Removed {}", file);
                }
            }
            Err(e) => {
                eprintln!("Failed to read file {}: {}", file, e);
            }
        }
    }

    if let Err(e) = repo.flush_staged() {
        eprintln!("Failed to flush staged objects: {:?}", e);
    }

    if let Err(e) = repo.sync_index() {
        eprintln!("Failed to sync index: {:?}", e);
    }
}

fn collect_files(path: &str, files: &mut Vec<String>, ignore_manager: &rustgit::ignore::IgnoreManager) {
    let normalized = path.strip_prefix("./").unwrap_or(path);
    if normalized.is_empty() || ignore_manager.is_ignored(normalized, false) {
        return;
    }

    if let Ok(metadata) = fs::metadata(path) {
        if metadata.is_dir() {
            if ignore_manager.is_ignored(normalized, true) {
                return;
            }
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    let entry_path = entry.path();
                    let entry_str = entry_path.to_str().unwrap().replace("\\", "/");
                    collect_files(&entry_str, files, ignore_manager);
                }
            }
        } else {
            files.push(normalized.to_string());
        }
    } else {
        // if file doesn't exist on disk, we might be staging a deletion.
        files.push(normalized.to_string());
    }
}
