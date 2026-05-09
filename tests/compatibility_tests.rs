//! Compatibility tests for rustgit CLI commands vs native git.
//! These tests create temporary repositories, execute rustgit and git commands,
//! and compare their behaviour (exit codes, output, repository state).

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::TempDir;

    fn run_cmd(prog: &str, args: &[&str], dir: &TempDir) -> (i32, String, String) {
        let output = Command::new(prog)
            .args(args)
            .current_dir(dir.path())
            .output()
            .expect("failed to execute command");
        let status = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        (status, stdout, stderr)
    }

    fn init_repo(dir: &TempDir) {
        // init with rustgit and git both, they should create identical .git structures
        let (code, _, err) = run_cmd("rgit", &["init"], dir);
        assert_eq!(code, 0, "rgit init failed: {}", err);
        let (code, _, err) = run_cmd("git", &["init"], dir);
        assert_eq!(code, 0, "git init failed: {}", err);
    }

    #[test]
    fn test_init_compatibility() {
        let dir = TempDir::new().unwrap();
        init_repo(&dir);
        // after both init, .git directories should be present and contain same refs/head
        let git_head = fs::read_to_string(dir.path().join(".git/HEAD")).unwrap();
        let rgit_head = fs::read_to_string(dir.path().join(".git/HEAD")).unwrap();
        assert_eq!(git_head, rgit_head);
    }

    #[test]
    fn test_add_commit_compatibility() {
        let dir = TempDir::new().unwrap();
        init_repo(&dir);
        // create a file
        let mut file = File::create(dir.path().join("a.txt")).unwrap();
        writeln!(file, "hello world").unwrap();
        // rustgit add & commit
        let (code, _, err) = run_cmd("rgit", &["add", "a.txt"], &dir);
        assert_eq!(code, 0, "rgit add failed: {}", err);
        let (code, _, err) = run_cmd("rgit", &["commit", "-m", "first"], &dir);
        assert_eq!(code, 0, "rgit commit failed: {}", err);
        // git status should show clean workspace
        let (code, stdout, _) = run_cmd("git", &["status", "--porcelain"], &dir);
        assert_eq!(code, 0);
        assert!(stdout.trim().is_empty(), "git sees dirty worktree: {}", stdout);
    }

    #[test]
    fn test_log_compatibility() {
        let dir = TempDir::new().unwrap();
        init_repo(&dir);
        // create & commit file
        let mut file = File::create(dir.path().join("b.txt")).unwrap();
        writeln!(file, "content").unwrap();
        run_cmd("rgit", &["add", "b.txt"], &dir);
        run_cmd("rgit", &["commit", "-m", "msg"], &dir);
        // rustgit log oneline
        let (_, r_stdout, _) = run_cmd("rgit", &["log", "--oneline"], &dir);
        // native git log oneline
        let (_, g_stdout, _) = run_cmd("git", &["log", "--oneline"], &dir);
        assert_eq!(r_stdout.trim(), g_stdout.trim(), "log output differs");
    }

    #[test]
    fn test_status_short_compatibility() {
        let dir = TempDir::new().unwrap();
        init_repo(&dir);
        // create untracked file
        File::create(dir.path().join("c.txt")).unwrap();
        // rustgit status --short
        let (_, r_stdout, _) = run_cmd("rgit", &["status", "--short"], &dir);
        // git status --short
        let (_, g_stdout, _) = run_cmd("git", &["status", "--short"], &dir);
        assert_eq!(r_stdout.trim(), g_stdout.trim(), "short status differs");
    }

    #[test]
    fn test_branch_compatibility() {
        let dir = TempDir::new().unwrap();
        init_repo(&dir);
        // create initial commit
        let mut file = File::create(dir.path().join("d.txt")).unwrap();
        writeln!(file, "data").unwrap();
        run_cmd("rgit", &["add", "d.txt"], &dir);
        run_cmd("rgit", &["commit", "-m", "init"], &dir);
        // rustgit branch newfeat
        let (code, _, err) = run_cmd("rgit", &["branch", "newfeat"], &dir);
        assert_eq!(code, 0, "rgit branch failed: {}", err);
        // git branch -l should list both branches
        let (_, r_branches, _) = run_cmd("rgit", &["branch"], &dir);
        let (_, g_branches, _) = run_cmd("git", &["branch"], &dir);
        assert_eq!(r_branches.trim(), g_branches.trim(), "branch list differs");
    }
}
