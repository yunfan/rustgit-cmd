use std::fs;
use crate::cli::StorageType;

pub fn execute(storage: &StorageType, short: bool) {
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    let branch_name = if let Some(head) = repo.read_head_str() {
        if let Some(branch) = head.strip_prefix("ref: refs/heads/") {
            branch.to_string()
        } else {
            "detached HEAD".to_string()
        }
    } else {
        "master".to_string()
    };

    if short {
        // Short format: emulate git status --short
        // A  <path>   added (staged)
        // M  <path>   modified (staged)
        // ?? <path>  untracked
        // We'll reuse existing logic to collect staged, modified, untracked
        // Collect staged files (as before)
        let mut staged_files = Vec::new();
        if let Some(content) = repo.read_index() {
            for line in content.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    // Check if file is modified relative to HEAD
                    let is_modified = if repo.file_exists(trimmed).unwrap_or(false) {
                        if let Ok(disk_content) = std::fs::read(trimmed) {
                            if let Ok(repo_content) = repo.read_file(trimmed) {
                                disk_content != repo_content.into_vec()
                            } else { true }
                        } else { true }
                    } else { true };
                    if is_modified {
                        staged_files.push(trimmed.to_string());
                    }
                }
            }
        }
        // Discover untracked files
        let ignore_manager = rustgit::ignore::IgnoreManager::new(".");
        let mut untracked_files = Vec::new();
        let mut dirs_to_visit = vec![".".to_string()];
        while let Some(current_dir) = dirs_to_visit.pop() {
            if let Ok(entries) = std::fs::read_dir(&current_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let path_str = path.to_str().unwrap().replace("\\", "/");
                    let normalized = path_str.strip_prefix("./").unwrap_or(&path_str);
                    if normalized.is_empty() { continue; }
                    if path.is_dir() {
                        if !ignore_manager.is_ignored(normalized, true) {
                            dirs_to_visit.push(path_str);
                        }
                    } else {
                        if ignore_manager.is_ignored(normalized, false) { continue; }
                        if !staged_files.contains(&normalized.to_string()) {
                            if !repo.file_exists(normalized).unwrap_or(false) {
                                untracked_files.push(normalized.to_string());
                            }
                        }
                    }
                }
            }
        }
        // Output short status lines
        for f in &staged_files {
            println!("A  {}", f);
        }
        for f in &untracked_files {
            println!("?? {}", f);
        }
        return;
    }

    // Normal verbose output (existing implementation)
    println!("位于分支 {}", branch_name);

    let head_hash = if branch_name == "detached HEAD" {
        repo.read_head_str().and_then(|h| rustgit::Hash::from_hex(&h))
    } else {
        repo.read_ref(&format!("refs/heads/{}", branch_name))
    };

    if let Some(hash) = head_hash {
        repo.set_head(hash);
        repo.discard_changes(); // This sets repo.root based on repo.head
    } else {
        println!("\n尚无提交\n");
    }

    let mut staged_files = Vec::new();
    if let Some(content) = repo.read_index() {
        for line in content.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                let is_modified = if repo.file_exists(trimmed).unwrap_or(false) {
                    if let Ok(disk_content) = std::fs::read(trimmed) {
                        if let Ok(repo_content) = repo.read_file(trimmed) {
                            disk_content != repo_content.into_vec()
                        } else { true }
                    } else { true }
                } else { true };
                if is_modified {
                    staged_files.push(trimmed.to_string());
                }
            }
        }
    }
    if !staged_files.is_empty() {
        println!("要提交的变更：");
        println!("  （使用 \"rgit reset HEAD <文件>...\" 以取消暂存）");
        for file in &staged_files {
            if repo.file_exists(file).unwrap_or(false) {
                println!("\t修改:   {}", file);
            } else {
                println!("\t新文件:   {}", file);
            }
        }
        println!();
    }

    let ignore_manager = rustgit::ignore::IgnoreManager::new(".");
    let mut untracked_files = Vec::new();
    let mut modified_files = Vec::new();
    let mut dirs_to_visit = vec![".".to_string()];
    while let Some(current_dir) = dirs_to_visit.pop() {
        if let Ok(entries) = std::fs::read_dir(&current_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let path_str = path.to_str().unwrap().replace("\\", "/");
                let normalized = path_str.strip_prefix("./").unwrap_or(&path_str);
                if normalized.is_empty() { continue; }
                if path.is_dir() {
                    if !ignore_manager.is_ignored(normalized, true) {
                        dirs_to_visit.push(path_str);
                    }
                } else {
                    if ignore_manager.is_ignored(normalized, false) { continue; }
                    if !staged_files.contains(&normalized.to_string()) {
                        if repo.file_exists(normalized).unwrap_or(false) {
                            if let Ok(disk_content) = std::fs::read(&path) {
                                if let Ok(repo_content) = repo.read_file(normalized) {
                                    if disk_content != repo_content.into_vec() {
                                        modified_files.push(normalized.to_string());
                                    }
                                }
                            }
                        } else {
                            untracked_files.push(normalized.to_string());
                        }
                    }
                }
            }
        }
    }
    if !modified_files.is_empty() {
        println!("尚未暂存以备提交的变更：");
        println!("  （使用 \"rgit add <文件>...\" 更新要提交的内容）");
        for file in &modified_files {
            println!("\t修改:   {}", file);
        }
        println!();
    }
    if !untracked_files.is_empty() {
        println!("未跟踪的文件:");
        println!("  （使用 \"rgit add <文件>...\" 以包含要提交的内容）");
        for file in &untracked_files {
            println!("\t{}", file);
        }
        println!();
    } else if staged_files.is_empty() && modified_files.is_empty() {
        println!("无文件要提交，干净的工作区");
    }
}
    let mut repo = match storage {
        StorageType::Memory => rustgit::Repository::new(),
        StorageType::Disk => rustgit::Repository::open_disk(".").unwrap_or_else(|_| {
            eprintln!("Failed to open disk repository. Did you run `rgit init`?");
            std::process::exit(1);
        }),
        StorageType::Kv => rustgit::Repository::init_kv(),
    };

    let branch_name = if let Some(head) = repo.read_head_str() {
        if let Some(branch) = head.strip_prefix("ref: refs/heads/") {
            branch.to_string()
        } else {
            "detached HEAD".to_string()
        }
    } else {
        "master".to_string()
    };

    println!("位于分支 {}", branch_name);

    let head_hash = if branch_name == "detached HEAD" {
        repo.read_head_str().and_then(|h| rustgit::Hash::from_hex(&h))
    } else {
        repo.read_ref(&format!("refs/heads/{}", branch_name))
    };

    if let Some(hash) = head_hash {
        repo.set_head(hash);
        repo.discard_changes(); // This sets repo.root based on repo.head
    } else {
        println!("\n尚无提交\n");
    }

    let mut staged_files = Vec::new();

    if let Some(content) = repo.read_index() {
        for line in content.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                // If the file is tracked in HEAD, check if it's actually modified
                let is_modified = if repo.file_exists(trimmed).unwrap_or(false) {
                    if let Ok(disk_content) = fs::read(trimmed) {
                        if let Ok(repo_content) = repo.read_file(trimmed) {
                            disk_content != repo_content.into_vec()
                        } else { true }
                    } else { true }
                } else { true }; // New file

                if is_modified {
                    staged_files.push(trimmed.to_string());
                }
            }
        }
    }

    if !staged_files.is_empty() {
        println!("要提交的变更：");
        println!("  （使用 \"rgit reset HEAD <文件>...\" 以取消暂存）");
        for file in &staged_files {
            if repo.file_exists(file).unwrap_or(false) {
                println!("\t修改:   {}", file);
            } else {
                println!("\t新文件:   {}", file);
            }
        }
        println!();
    }

    let ignore_manager = rustgit::ignore::IgnoreManager::new(".");

    // Discover untracked and modified files
    let mut untracked_files = Vec::new();
    let mut modified_files = Vec::new();
    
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

                    if !staged_files.contains(&normalized.to_string()) {
                        if repo.file_exists(normalized).unwrap_or(false) {
                            // Check if modified
                            if let Ok(disk_content) = fs::read(&path) {
                                if let Ok(repo_content) = repo.read_file(normalized) {
                                    if disk_content != repo_content.into_vec() {
                                        modified_files.push(normalized.to_string());
                                    }
                                }
                            }
                        } else {
                            untracked_files.push(normalized.to_string());
                        }
                    }
                }
            }
        }
    }

    if !modified_files.is_empty() {
        println!("尚未暂存以备提交的变更：");
        println!("  （使用 \"rgit add <文件>...\" 更新要提交的内容）");
        for file in &modified_files {
            println!("\t修改:   {}", file);
        }
        println!();
    }

    if !untracked_files.is_empty() {
        println!("未跟踪的文件:");
        println!("  （使用 \"rgit add <文件>...\" 以包含要提交的内容）");
        for file in &untracked_files {
            println!("\t{}", file);
        }
        println!();
    } else if staged_files.is_empty() && modified_files.is_empty() {
        println!("无文件要提交，干净的工作区");
    }
}
