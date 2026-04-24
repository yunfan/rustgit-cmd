use crate::cli::StorageType;

pub fn execute(name: &Option<String>, delete: bool, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    if let Some(branch_name) = name {
        let ref_path = format!("refs/heads/{}", branch_name);
        if delete {
            if repo.delete_ref(&ref_path).is_ok() {
                println!("Deleted branch {}", branch_name);
            } else {
                eprintln!("Error deleting branch {}", branch_name);
            }
        } else {
            // Create branch
            if let Some(head_hash) = repo.read_ref("refs/heads/master").or_else(|| {
                // If master doesn't exist, try resolving current HEAD directly
                if let Some(head) = repo.read_head_str() {
                    if let Some(branch) = head.strip_prefix("ref: ") {
                        repo.read_ref(branch)
                    } else {
                        rustgit::Hash::from_hex(&head)
                    }
                } else {
                    None
                }
            }) {
                if repo.write_ref(&ref_path, head_hash).is_ok() {
                    println!("Created branch {}", branch_name);
                } else {
                    eprintln!("Failed to create branch {}", branch_name);
                }
            } else {
                eprintln!("fatal: Not a valid object name: 'master'. Cannot create branch without commits.");
            }
        }
    } else {
        // List branches
        let current_branch = if let Some(head) = repo.read_head_str() {
            if let Some(branch) = head.strip_prefix("ref: refs/heads/") {
                branch.to_string()
            } else {
                "".to_string()
            }
        } else {
            "master".to_string() // default assumption if empty
        };

        match repo.list_refs("refs/heads/") {
            Ok(refs) => {
                for (branch, _) in refs {
                    let display_name = branch.strip_prefix("refs/heads/").unwrap_or(&branch);
                    if display_name == current_branch {
                        println!("* {}", display_name);
                    } else {
                        println!("  {}", display_name);
                    }
                }
            }
            Err(_) => {
                // No branches yet
            }
        }
    }
}
