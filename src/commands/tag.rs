use crate::cli::StorageType;

pub fn execute(name: &Option<String>, delete: bool, annotate: bool, message: &Option<String>, storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    if let Some(tag_name) = name {
        let ref_path = format!("refs/tags/{}", tag_name);
        if delete {
            if repo.delete_ref(&ref_path).is_ok() {
                println!("Deleted tag '{}'", tag_name);
            } else {
                eprintln!("Error deleting tag '{}'", tag_name);
            }
        } else {
            // Create tag
            let head_hash = if let Some(head) = repo.read_head_str() {
                if let Some(branch) = head.strip_prefix("ref: ") {
                    repo.read_ref(branch)
                } else {
                    rustgit::Hash::from_hex(&head)
                }
            } else {
                None
            };
            
            // Fallback to master if HEAD resolution fails
            let target = head_hash.or_else(|| repo.read_ref("refs/heads/master"));

            if let Some(hash) = target {
                let mut tag_hash_to_write = hash;
                
                // Annotated Tag
                if annotate || message.is_some() {
                    let msg = message.as_deref().unwrap_or("").to_string();
                    let tagger = ("rgit_user", "rgit@localhost");
                    if let Ok(tag_obj_hash) = repo.create_annotated_tag(hash, tag_name, &msg, tagger, None) {
                        tag_hash_to_write = tag_obj_hash;
                    } else {
                        eprintln!("fatal: Failed to create annotated tag object");
                        return;
                    }
                }

                if repo.write_ref(&ref_path, tag_hash_to_write).is_ok() {
                    println!("Created tag '{}' at {}", tag_name, tag_hash_to_write);
                } else {
                    eprintln!("Failed to create tag '{}'", tag_name);
                }
            } else {
                eprintln!("fatal: Failed to resolve HEAD as a valid ref. Cannot tag.");
            }
        }
    } else {
        // List tags
        match repo.list_refs("refs/tags/") {
            Ok(refs) => {
                for (tag, _) in refs {
                    // tag might be "refs/tags/v1.0", we just want the name
                    let display_name = tag.strip_prefix("refs/tags/").unwrap_or(&tag);
                    println!("{}", display_name);
                }
            }
            Err(_) => {}
        }
    }
}
