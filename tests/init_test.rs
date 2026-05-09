// rustgit-cmd/tests/init_test.rs
// 验证 `rgit init` 能创建可被原生 git 识别的仓库，并且首次提交的作者信息匹配。

use std::process::Command;
use std::fs;
use std::path::Path;
use crate::common::create_test_repo;

fn run(bin: &str, args: &[&str], dir: &Path) -> String {
    let out = Command::new(bin)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run command");
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn init_and_first_commit() {
    let td = create_test_repo();
    // init
    run("rgit", &["init"], &td);

    // 创建文件并提交
    fs::write(td.path().join("a.txt"), "hello\n").unwrap();
    run("rgit", &["add", "."], td.path());
    run("rgit", &["commit", "-m", "first"], td.path());

    // 用原生 git 查看提交信息
    let info = run(
        "git",
        &["log", "-1", "--pretty=%an|%ae|%s"],
        td.path(),
    );
    let parts: Vec<_> = info.split('|').collect();
    assert_eq!(parts[0], "Rustgit");
    assert_eq!(parts[2], "first");
}
