use std::fs;
use crate::cli::StorageType;

pub fn execute(message: &String, storage: &StorageType) {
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

    // Re-stage files from the tracking index
    let index_path = std::path::Path::new(".git/rustgit_index.txt");
    if index_path.exists() {
        if let Ok(content) = fs::read_to_string(index_path) {
            for file in content.lines() {
                if let Ok(data) = fs::read(file) {
                    let _ = repo.stage(file, Some((data, rustgit::FileType::RegularFile)));
                }
            }
        }
        let _ = fs::remove_file(index_path);
    }

    // Set the HEAD correctly so the commit graph is linked
    let refs_path = std::path::Path::new(".git/refs/heads/master");
    if refs_path.exists() {
        if let Ok(head_hash_str) = fs::read_to_string(refs_path) {
            if let Some(hash) = rustgit::Hash::from_hex(head_hash_str.trim()) {
                repo.set_head(hash);
            }
        }
    }

    // Using placeholder author and committer
    let author = ("rgit_user", "rgit@localhost");
    let committer = ("rgit_user", "rgit@localhost");

    match repo.commit(message, author, committer, None) {
        Ok(hash) => {
            let hash_hex = hash.to_string(); // Hex string format
            
            // Update master branch ref so native git recognizes it
            let refs_path = std::path::Path::new(".git/refs/heads/master");
            if let Ok(mut f) = std::fs::File::create(refs_path) {
                use std::io::Write;
                writeln!(f, "{}", hash_hex).unwrap();
            }

            println!("[master {}] {}", hash_hex, message);
        }
        Err(e) => {
            eprintln!("Failed to commit: {:?}", e);
            std::process::exit(1);
        }
    }
}
