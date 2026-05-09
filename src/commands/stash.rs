use crate::cli::StorageType;
use std::fs;

pub fn execute(action: &str, message: &Option<String>, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    if action == "save" {
        if let Err(e) = repo.load_index() {
            eprintln!("Failed to load index: {:?}", e);
            std::process::exit(1);
        }

        let ignore_manager = rustgit::ignore::IgnoreManager::new(".");
        let mut expanded_files = Vec::new();
        collect_files(".", &mut expanded_files, &ignore_manager);

        for file in expanded_files {
            match fs::read(&file) {
                Ok(data) => {
                    let _ = repo.stage(&file, Some((data, rustgit::FileType::RegularFile)));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    let _ = repo.stage(&file, None);
                }
                _ => {}
            }
        }

        if let Err(e) = repo.flush_staged() {
            eprintln!("Failed to flush staged objects: {:?}", e);
            return;
        }

        let msg = message.as_deref().unwrap_or("WIP on master");
        if let Err(e) = repo.commit_stash(msg) {
            eprintln!("Failed to commit stash: {:?}", e);
            return;
        }

        println!("Saved working directory and index state WIP on master: {}", msg);

        // Reset hard to HEAD
        crate::commands::reset::execute(&Some("HEAD".to_string()), false, true, storage);

    } else if action == "pop" {
        match repo.pop_stash() {
            Ok(stash_hash) => {
                repo.set_head(stash_hash);
                repo.discard_changes();

                let mut files_in_tree = Vec::new();
                if let Err(e) = crate::commands::checkout::checkout_tree(&repo, "", &mut files_in_tree) {
                    eprintln!("Warning: Some files might not have been fully restored: {:?}", e);
                }

                if matches!(storage, StorageType::Disk) {
                    let _ = repo.sync_index();
                }

                println!("Restored stash state.");
            }
            Err(rustgit::Error::MissingObject) => {
                println!("No stash entries found.");
            }
            Err(e) => {
                eprintln!("Failed to pop stash: {:?}", e);
            }
        }
    } else {
        eprintln!("Unknown stash action: {}", action);
    }
}

fn collect_files(path: &str, files: &mut Vec<String>, ignore_manager: &rustgit::ignore::IgnoreManager) {
    let normalized = path.strip_prefix("./").unwrap_or(path);
    if normalized.is_empty() || ignore_manager.is_ignored(normalized, false) {
        if !normalized.is_empty() {
            return;
        }
    }

    if let Ok(metadata) = fs::metadata(path) {
        if metadata.is_dir() {
            if !normalized.is_empty() && ignore_manager.is_ignored(normalized, true) {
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
        files.push(normalized.to_string());
    }
}
