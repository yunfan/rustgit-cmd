use std::fs;
use crate::cli::StorageType;

pub fn execute(storage: &StorageType) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    if let Err(e) = repo.load_index() {
        eprintln!("Failed to load index: {:?}", e);
        std::process::exit(1);
    }

    let ignore_manager = rustgit::ignore::IgnoreManager::new(".");
    let mut modified_files = Vec::new();

    // Collect modified files between index and working tree
    let mut dirs_to_visit = vec![".".to_string()];
    while let Some(current_dir) = dirs_to_visit.pop() {
        if let Ok(entries) = fs::read_dir(&current_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let path_str = path.to_str().unwrap().replace("\\", "/");
                let normalized = path_str.strip_prefix("./").unwrap_or(&path_str);
                
                if normalized.is_empty() {
                    continue;
                }

                if path.is_dir() {
                    if !ignore_manager.is_ignored(normalized, true) {
                        dirs_to_visit.push(path_str);
                    }
                } else {
                    if ignore_manager.is_ignored(normalized, false) {
                        continue;
                    }

                    if repo.file_exists(normalized).unwrap_or(false) {
                        // File exists in index, check if modified in worktree
                        if let Ok(disk_content) = fs::read_to_string(&path) {
                            if let Ok(repo_content) = repo.read_text(normalized) {
                                if disk_content != repo_content {
                                    modified_files.push((normalized.to_string(), repo_content, disk_content));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Process and print diffs
    if modified_files.is_empty() {
        return;
    }

    for (file_path, old_text, new_text) in modified_files {
        let diff = rustgit::diff::diff_text(&old_text, &new_text, &file_path);
        
        println!("diff --git a/{} b/{}", file_path, file_path);
        println!("--- a/{}", file_path);
        println!("+++ b/{}", file_path);

        for hunk in diff.hunks {
            print!("\x1b[36m{}\x1b[0m", hunk.header); // Cyan color for header
            for (sign, line) in hunk.lines {
                let color = match sign {
                    '-' => "\x1b[31m", // Red
                    '+' => "\x1b[32m", // Green
                    _ => "\x1b[0m",    // Reset
                };
                let reset = "\x1b[0m";
                print!("{}{}{}{}", color, sign, line, reset);
            }
        }
    }
}
