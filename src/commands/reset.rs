use crate::cli::StorageType;


pub fn execute(target: &Option<String>, soft: bool, hard: bool, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    if soft && hard {
        eprintln!("fatal: Cannot do hard and soft reset simultaneously");
        std::process::exit(1);
    }

    let target_str = target.clone().unwrap_or_else(|| "HEAD".to_string());
    
    // Resolve target hash
    let hash_to_reset = if target_str == "HEAD" {
        repo.read_head_str()
            .and_then(|head| {
                if let Some(branch) = head.strip_prefix("ref: ") {
                    repo.read_ref(branch)
                } else {
                    rustgit::Hash::from_hex(&head)
                }
            })
    } else {
        repo.read_ref(&format!("refs/heads/{}", target_str))
            .or_else(|| repo.read_ref(&format!("refs/tags/{}", target_str)))
            .or_else(|| rustgit::Hash::from_hex(&target_str))
    };

    let target_hash = match hash_to_reset {
        Some(h) => h,
        None => {
            eprintln!("fatal: ambiguous argument '{}': unknown revision or path", target_str);
            std::process::exit(128);
        }
    };

    // Update the reference
    let current_head = repo.read_head_str();
    if let Some(head) = current_head {
        if let Some(branch) = head.strip_prefix("ref: ") {
            if repo.write_ref(branch, target_hash).is_err() {
                eprintln!("fatal: could not update branch {}", branch);
                return;
            }
        } else {
            // Detached HEAD
            if repo.write_head_str(&target_hash.to_string()).is_err() {
                eprintln!("fatal: could not update detached HEAD");
                return;
            }
        }
    } else {
        // If repo is empty, we can't reset
        eprintln!("fatal: ambiguous argument '{}': unknown revision or path", target_str);
        return;
    }

    // Update internal head pointer and root tree
    repo.set_head(target_hash);
    repo.discard_changes();

    if soft {
        return;
    }

    if !soft && !hard {
        eprintln!("fatal: rgit currently only supports --soft or --hard reset.");
        std::process::exit(1);
    }

    // Both Mixed and Hard resets require updating the index.
    // For Hard reset, we also write to working tree.
    let mut files_in_tree = Vec::new();
    
    if hard {
        println!("HEAD is now at {}", target_hash);
        if let Err(e) = crate::commands::checkout::checkout_tree(&repo, "", &mut files_in_tree) {
            eprintln!("Warning: Some files might not have been fully restored: {:?}", e);
        }
    }

    // Rebuild index
    if matches!(storage, StorageType::Disk) {
        let _ = repo.sync_index();
    }
}

