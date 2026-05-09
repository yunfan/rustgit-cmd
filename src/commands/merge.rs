use crate::cli::StorageType;
use rustgit::internals::{ObjectType, CommitField, get_commit_field};
use rustgit::Hash;
use std::collections::HashSet;

pub fn execute(target: &String, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    let head_str = repo.read_head_str().unwrap_or_else(|| "ref: refs/heads/master".to_string());
    
    // Resolve HEAD
    let head_hash = if let Some(branch) = head_str.strip_prefix("ref: ") {
        repo.read_ref(branch)
    } else {
        rustgit::Hash::from_hex(&head_str)
    };

    let head_hash = match head_hash {
        Some(h) => h,
        None => {
            eprintln!("fatal: HEAD is not pointing to a valid commit");
            std::process::exit(1);
        }
    };

    // Resolve target
    let target_hash = repo.read_ref(&format!("refs/heads/{}", target))
        .or_else(|| repo.read_ref(&format!("refs/tags/{}", target)))
        .or_else(|| rustgit::Hash::from_hex(target));

    let target_hash = match target_hash {
        Some(h) => h,
        None => {
            eprintln!("fatal: ambiguous argument '{}': unknown revision or path", target);
            std::process::exit(128);
        }
    };

    if head_hash == target_hash {
        println!("Already up to date.");
        return;
    }

    // Find Lowest Common Ancestor (LCA)
    let mut head_ancestors = HashSet::new();
    let mut current = head_hash;
    head_ancestors.insert(current);

    loop {
        if let Some(commit_data) = repo.get_object(current, ObjectType::Commit) {
            if let Ok(Some(parent_str)) = get_commit_field(&commit_data, CommitField::Parent(0)) {
                if let Some(h) = Hash::from_hex(parent_str) {
                    current = h;
                    head_ancestors.insert(current);
                    continue;
                }
            }
        }
        break;
    }

    let mut current_target = target_hash;
    let mut lca = None;

    loop {
        if head_ancestors.contains(&current_target) {
            lca = Some(current_target);
            break;
        }

        if let Some(commit_data) = repo.get_object(current_target, ObjectType::Commit) {
            if let Ok(Some(parent_str)) = get_commit_field(&commit_data, CommitField::Parent(0)) {
                if let Some(h) = Hash::from_hex(parent_str) {
                    current_target = h;
                    continue;
                }
            }
        }
        break;
    }

    let lca = match lca {
        Some(h) => h,
        None => {
            eprintln!("fatal: refusing to merge unrelated histories");
            std::process::exit(128);
        }
    };

    if lca == target_hash {
        println!("Already up to date.");
        return;
    }

    if lca == head_hash {
        // Fast-forward merge
        println!("Updating {}..{}", &head_hash.to_string()[..7], &target_hash.to_string()[..7]);
        println!("Fast-forward");

        // Update branch ref
        if let Some(branch) = head_str.strip_prefix("ref: ") {
            if repo.write_ref(branch, target_hash).is_err() {
                eprintln!("fatal: could not update branch {}", branch);
                return;
            }
        } else {
            if repo.write_head_str(&target_hash.to_string()).is_err() {
                eprintln!("fatal: could not update detached HEAD");
                return;
            }
        }

        repo.set_head(target_hash);
        repo.discard_changes();

        // Restore working tree
        let mut checked_out_files = Vec::new();
        if let Err(e) = crate::commands::checkout::checkout_tree(&repo, "", &mut checked_out_files) {
            eprintln!("Warning: Some files might not have been fully restored: {:?}", e);
        }

        // Rebuild index
        if matches!(storage, StorageType::Disk) {
            let _ = repo.sync_index();
        }

    } else {
        eprintln!("fatal: Need a 3-way merge. rgit currently only supports Fast-forward merges.");
        std::process::exit(1);
    }
}
