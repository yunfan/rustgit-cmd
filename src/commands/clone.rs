
use rustgit::{Remote, Reference};
use std::fs;
use std::path::Path;

pub fn execute(url: &String, path: &Option<String>) {
    // Determine the target directory
    let target_dir = match path {
        Some(p) => p.clone(),
        None => {
            // Try to extract repo name from url (e.g. git@github.com:user/repo.git -> repo)
            let mut name = url.as_str();
            if name.ends_with(".git") {
                name = &name[..name.len() - 4];
            }
            if let Some(pos) = name.rfind('/') {
                name = &name[pos + 1..];
            }
            if name.is_empty() {
                "rustgit-repo".to_string()
            } else {
                name.to_string()
            }
        }
    };

    println!("Cloning into '{}'...", target_dir);

    let target_path = Path::new(&target_dir);
    if target_path.exists() {
        eprintln!("fatal: destination path '{}' already exists and is not an empty directory.", target_dir);
        std::process::exit(128);
    }

    if let Err(e) = fs::create_dir_all(target_path) {
        eprintln!("fatal: could not create work tree dir '{}': {}", target_dir, e);
        std::process::exit(128);
    }

    // Change working directory to the new target
    if let Err(e) = std::env::set_current_dir(target_path) {
        eprintln!("fatal: could not switch to work tree dir '{}': {}", target_dir, e);
        std::process::exit(128);
    }

    // Initialize the repository
    let mut repo = rustgit::Repository::init_disk(".").unwrap_or_else(|_| {
        eprintln!("fatal: failed to initialize empty Git repository in {}", target_dir);
        std::process::exit(1);
    });

    // Parses git@github.com:user/repo.git
    let (username, rest) = url.split_once('@').unwrap_or(("git", url));
    let (host_str, repo_path) = rest.split_once(':').unwrap_or((rest, ""));
    let host = if host_str.contains(':') { host_str.to_string() } else { format!("{}:22", host_str) };

    let keypair = rustgit::create_ed25519_keypair();

    let remote = Remote::new(
        host.into(),
        username.into(),
        repo_path.into(),
        keypair.into(),
    );

    println!("Connecting to {}...", remote.host);

    match repo.clone(&remote, Reference::Head, None) {
        Ok(_) => {
            println!("Receiving objects... Done.");
            println!("Resolving deltas... Done.");

            // Perform checkout!
            let head_hash = repo.read_ref("refs/heads/master").or_else(|| {
                repo.read_head_str().and_then(|h| rustgit::Hash::from_hex(h.trim()))
            });

            if let Some(hash) = head_hash {
                repo.set_head(hash);
                repo.discard_changes();
                // Write objects to disk
                println!("Updating working tree...");
                let mut checked_out_files = Vec::new();
                if let Err(e) = crate::commands::checkout::checkout_tree(&repo, "", &mut checked_out_files) {
                    eprintln!("Warning: failed to restore some files: {:?}", e);
                } else {
                    let _ = repo.write_index(&checked_out_files.join("\n"));
                }
            }
        }
        Err(e) => {
            eprintln!("fatal: clone failed: {:?}", e);
            std::process::exit(128);
        }
    }
}
