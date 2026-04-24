use std::fs;
use std::path::Path;
use crate::cli::StorageType;

pub fn execute(storage: &StorageType) {
    match storage {
        StorageType::Memory | StorageType::Kv => {
            eprintln!("Status only supported on disk backend currently.");
            std::process::exit(1);
        }
        StorageType::Disk => {}
    }

    let git_dir = Path::new(".git");
    if !git_dir.exists() {
        eprintln!("fatal: not a git repository (or any of the parent directories): .git");
        std::process::exit(1);
    }

    // Determine current branch
    let head_path = git_dir.join("HEAD");
    let branch_name = if head_path.exists() {
        let head_content = fs::read_to_string(head_path).unwrap_or_default();
        if let Some(branch) = head_content.trim().strip_prefix("ref: refs/heads/") {
            branch.to_string()
        } else {
            "detached HEAD".to_string()
        }
    } else {
        "master".to_string()
    };

    println!("位于分支 {}", branch_name);

    let refs_path = git_dir.join(format!("refs/heads/{}", branch_name));
    if !refs_path.exists() {
        println!("\n尚无提交\n");
    }

    let index_path = git_dir.join("rustgit_index.txt");
    let mut staged_files = Vec::new();

    if index_path.exists() {
        if let Ok(content) = fs::read_to_string(&index_path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    staged_files.push(trimmed.to_string());
                }
            }
        }
    }

    if !staged_files.is_empty() {
        println!("要提交的变更：");
        println!("  （使用 \"rgit reset HEAD <文件>...\" 以取消暂存）");
        for file in &staged_files {
            println!("\t新文件:   {}", file);
        }
        println!();
    }

    // Discover untracked files
    let mut untracked_files = Vec::new();
    if let Ok(entries) = fs::read_dir(".") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if !staged_files.contains(&name.to_string()) {
                        untracked_files.push(name.to_string());
                    }
                }
            }
        }
    }

    if !untracked_files.is_empty() {
        println!("未跟踪的文件:");
        println!("  （使用 \"rgit add <文件>...\" 以包含要提交的内容）");
        for file in untracked_files {
            println!("\t{}", file);
        }
        println!();
    } else if staged_files.is_empty() {
        println!("无文件要提交，干净的工作区");
    }
}
