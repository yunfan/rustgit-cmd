use crate::cli::StorageType;

pub fn execute(path: &String, storage: &StorageType) {
    println!("Initializing git repository at {} with {:?} storage", path, storage);
    
    let repo_result = match storage {
        StorageType::Memory => Ok(rustgit::Repository::new()),
        StorageType::Disk => rustgit::Repository::init_disk(path),
        StorageType::Kv => Ok(rustgit::Repository::init_kv()),
    };
    
    match repo_result {
        Ok(_) => println!("Repository initialized successfully."),
        Err(_) => eprintln!("Failed to initialize repository."),
    }
}
