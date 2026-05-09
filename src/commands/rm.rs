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

    for file in files {
        if let Err(err) = repo.stage(file, None) {
            eprintln!("Failed to stage deletion for {}: {:?}", file, err);
        } else {
            // Also physically remove it from disk if it exists
            let _ = std::fs::remove_file(file);
            println!("rm '{}'", file);
        }
    }

    if let Err(e) = repo.flush_staged() {
        eprintln!("Failed to flush staged objects: {:?}", e);
    }

    if let Err(e) = repo.sync_index() {
        eprintln!("Failed to sync index: {:?}", e);
    }
}
