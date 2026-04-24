use std::fs;
use crate::cli::StorageType;

pub fn execute(message: &String, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    if let Some(content) = repo.read_index() {
        for file in content.lines() {
            let file = file.trim();
            if file.is_empty() { continue; }
            if let Ok(data) = fs::read(file) {
                let _ = repo.stage(file, Some((data, rustgit::FileType::RegularFile)));
            }
        }
        // In native git, we DO NOT clear the index after commit.
        // For Disk storage, clearing .git/index would make git think all files are deleted.
        if matches!(storage, StorageType::Memory | StorageType::Kv) {
            let _ = repo.clear_index();
        }
    }

    // Determine current branch
    let head_str = repo.read_head_str().unwrap_or_else(|| "ref: refs/heads/master".to_string());
    let current_ref = if head_str.starts_with("ref: ") {
        Some(head_str[5..].to_string())
    } else {
        None
    };

    let branch_name = current_ref.as_deref()
        .and_then(|r| r.strip_prefix("refs/heads/"))
        .unwrap_or("detached HEAD");

    // Set the HEAD correctly so the commit graph is linked
    if let Some(ref ref_path) = current_ref {
        if let Some(hash) = repo.read_ref(ref_path) {
            repo.set_head(hash);
        }
    } else if let Some(hash) = rustgit::Hash::from_hex(&head_str) {
        repo.set_head(hash);
    }

    // Using placeholder author and committer
    let author = ("rgit_user", "rgit@localhost");
    let committer = ("rgit_user", "rgit@localhost");

    match repo.commit(message, author, committer, None) {
        Ok(hash) => {
            if let Some(ref ref_path) = current_ref {
                let _ = repo.write_ref(ref_path, hash);
            } else {
                let _ = repo.write_head_str(&hash.to_string());
            }
            println!("[{} {}] {}", branch_name, hash, message);
        }
        Err(e) => {
            eprintln!("Failed to commit: {:?}", e);
            std::process::exit(1);
        }
    }
}
