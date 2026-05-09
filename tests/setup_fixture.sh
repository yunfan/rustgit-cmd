#!/usr/bin/env bash
# 初始化一个用于手动测试的 fixture 仓库
# 该脚本会在当前目录下创建 ./fixture_repo 并执行 rgit init、首次提交等操作。

set -e

REPO_DIR="fixture_repo"

# 移除旧的目录（如果存在）
if [ -d "$REPO_DIR" ]; then
  rm -rf "$REPO_DIR"
fi

mkdir "$REPO_DIR"
cd "$REPO_DIR"

# 初始化 rustgit 仓库
rgit init

# 创建一些文件并提交
echo "first line" > a.txt
rgit add a.txt
rgit commit -m "initial commit"

# 创建分支并切换
rgit branch feature
rgit checkout feature

echo "feature work" > feature.txt
rgit add feature.txt
rgit commit -m "feature commit"

# 返回上层目录
cd ..

echo "Fixture repository created at $REPO_DIR"
