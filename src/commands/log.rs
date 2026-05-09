use crate::cli::StorageType;
use rustgit::internals::{ObjectType, CommitField, get_commit_field};
use rustgit::Hash;

pub fn execute(storage: &StorageType, oneline: bool, graph: bool, max: usize) {
    let repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    let head_hash = repo.read_ref("refs/heads/master");
    if head_hash.is_none() {
        eprintln!("致命错误：您的当前分支 'master' 尚无任何提交");
        return;
    }

    let mut current_hash = head_hash.unwrap();
    let mut printed = 0usize;
    loop {
        if let Some(commit_data) = repo.get_object(current_hash, ObjectType::Commit) {
            // extract fields
            let author = get_commit_field(&commit_data, CommitField::Author).unwrap().unwrap_or("Unknown");
            let email = get_commit_field(&commit_data, CommitField::AuthorEmail).unwrap().unwrap_or("Unknown");
            let timestamp_str = get_commit_field(&commit_data, CommitField::AuthorTimestamp).unwrap().unwrap_or("0");
            let tz = get_commit_field(&commit_data, CommitField::AuthorTimezone).unwrap().unwrap_or("+0000");
            let msg = get_commit_field(&commit_data, CommitField::Message).unwrap().unwrap_or("");
            let first_line = msg.lines().next().unwrap_or("");

            if oneline {
                if graph {
                    print!("* ");
                }
                println!("{} {}", current_hash, first_line);
            } else {
                if graph {
                    print!("* ");
                }
                println!("commit {}", current_hash);
                println!("Author: {} <{}>", author, email);
                println!("Date:   {} {}", timestamp_str, tz);
                println!("\n    {}\n", msg);
            }

            printed += 1;
            if max != 0 && printed >= max {
                break;
            }
            // move to parent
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

    let repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    let head_hash = repo.read_ref("refs/heads/master");
    if head_hash.is_none() {
        eprintln!("致命错误：您的当前分支 'master' 尚无任何提交");
        return;
    }

    let mut current_hash = head_hash.unwrap();

    loop {
        if let Some(commit_data) = repo.get_object(current_hash, ObjectType::Commit) {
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
