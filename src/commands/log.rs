use crate::cli::StorageType;
use rustgit::internals::{ObjectType, CommitField, get_commit_field, StorageBackend};
use rustgit::Hash;
use rustgit::storage::git_disk::GitDiskStorage;

pub fn execute(storage: &StorageType) {
    match storage {
        StorageType::Memory | StorageType::Kv => {
            eprintln!("Log only supported on disk backend currently.");
            std::process::exit(1);
        }
        StorageType::Disk => {}
    }

    let refs_path = std::path::Path::new(".git/refs/heads/master");
    if !refs_path.exists() {
        eprintln!("致命错误：您的当前分支 'master' 尚无任何提交");
        return;
    }

    let head_hash_str = std::fs::read_to_string(refs_path).unwrap_or_default();
    let head_hash_str = head_hash_str.trim();
    if head_hash_str.is_empty() {
        eprintln!("致命错误：您的当前分支 'master' 尚无任何提交");
        return;
    }

    let mut current_hash = Hash::from_hex(head_hash_str).unwrap_or_else(|| {
        eprintln!("Invalid hash in HEAD");
        std::process::exit(1);
    });

    let storage_backend = GitDiskStorage::new(".").unwrap_or_else(|_| {
        eprintln!("Failed to open disk repository. Did you run `rgit init`?");
        std::process::exit(1);
    });

    loop {
        if let Some(commit_data) = storage_backend.get_as(current_hash, ObjectType::Commit) {
            let author = get_commit_field(&commit_data, CommitField::Author).unwrap().unwrap_or("Unknown");
            let email = get_commit_field(&commit_data, CommitField::AuthorEmail).unwrap().unwrap_or("Unknown");
            let timestamp_str = get_commit_field(&commit_data, CommitField::AuthorTimestamp).unwrap().unwrap_or("0");
            let tz = get_commit_field(&commit_data, CommitField::AuthorTimezone).unwrap().unwrap_or("+0000");
            let msg = get_commit_field(&commit_data, CommitField::Message).unwrap().unwrap_or("");

            println!("commit {}", current_hash);
            println!("Author: {} <{}>", author, email);
            println!("Date:   {} {}", timestamp_str, tz);
            println!("\n    {}\n", msg);

            if let Ok(Some(parent_str)) = get_commit_field(&commit_data, CommitField::Parent(0)) {
                if let Some(h) = Hash::from_hex(parent_str) {
                    current_hash = h;
                } else {
                    break;
                }
            } else {
                break;
            }
        } else {
            break;
        }
    }
}
