use crate::cli::StorageType;
use rustgit::EntryType;
use std::fs;
use std::path::Path;

pub fn execute(target: &String, create: bool, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    let target_ref_path = format!("refs/heads/{}", target);

    if create {
        // Create branch first
        let current_head = repo.read_head_str()
            .and_then(|head| {
                if let Some(branch) = head.strip_prefix("ref: ") {
                    repo.read_ref(branch)
                } else {
                    rustgit::Hash::from_hex(&head)
                }
            })
            .or_else(|| repo.read_ref("refs/heads/master"));

        if let Some(hash) = current_head {
            if repo.write_ref(&target_ref_path, hash).is_err() {
                eprintln!("Failed to create branch {}", target);
                return;
            }
            println!("Switched to a new branch '{}'", target);
        } else {
            eprintln!("fatal: Cannot create branch without a valid HEAD");
            return;
        }
    } else {
        // Just switch
        if repo.read_ref(&target_ref_path).is_none() && repo.read_ref(&format!("refs/tags/{}", target)).is_none() {
            // Also check if it's a direct hash
            if rustgit::Hash::from_hex(target).is_none() {
                eprintln!("error: pathspec '{}' did not match any file(s) known to git", target);
                return;
            }
        }
    }

    // Determine hash
    let hash_to_checkout = repo.read_ref(&target_ref_path)
        .or_else(|| repo.read_ref(&format!("refs/tags/{}", target)))
        .or_else(|| rustgit::Hash::from_hex(target));

    if let Some(hash) = hash_to_checkout {
        // Update HEAD pointer
        let new_head = if repo.read_ref(&target_ref_path).is_some() {
            format!("ref: {}", target_ref_path)
        } else {
            hash.to_string()
        };

        if repo.write_head_str(&new_head).is_err() {
            eprintln!("Failed to write HEAD");
            return;
        }
        repo.set_head(hash);

        // Update root and directories
        repo.discard_changes();

        // Restore working tree!
        // Both Disk and KV storage manage physical files in the working directory.
        // (Memory storage can also map to the physical directory during tests).
        println!("Restoring working tree...");
        let mut checked_out_files = Vec::new();
        if let Err(e) = checkout_tree(&repo, "", &mut checked_out_files) {
            eprintln!("Warning: Some files might not have been fully restored: {:?}", e);
        } else {
            if matches!(storage, StorageType::Disk) {
                let _ = repo.write_index(&checked_out_files.join("\n"));
            }
            if !create {
                println!("Switched to branch '{}'", target);
            }
        }
    } else {
        eprintln!("Failed to resolve target commit.");
    }
}

pub fn checkout_tree(repo: &rustgit::Repository, current_path: &str, checked_out_files: &mut Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let mut files = Vec::new();
    let mut dirs = Vec::new();

    let _ = repo.for_each_entry(current_path, EntryType::All, |name, mode, hash| {
        let full_path = if current_path.is_empty() {
            name.to_string()
        } else {
            format!("{}/{}", current_path, name)
        };
        
        match mode {
            rustgit::Mode::Directory => dirs.push(full_path),
            _ => files.push((full_path, hash)),
        }
    });

    for (file_path, _hash) in files {
        // We skip hidden directories natively (.git)
        if file_path.starts_with(".git/") || file_path == ".git" {
            continue;
        }

        if let Ok(content) = repo.read_file(&file_path) {
            if let Some(parent) = Path::new(&file_path).parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&file_path, content);
            checked_out_files.push(file_path);
        }
    }

    for dir_path in dirs {
        if dir_path.starts_with(".git/") || dir_path == ".git" {
            continue;
        }
        let _ = fs::create_dir_all(&dir_path);
        let _ = checkout_tree(repo, &dir_path, checked_out_files);
    }

    Ok(())
}
