use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "rustgit-cmd")]
#[command(about = "A basic Git client built on rustgit", long_about = None)]
pub struct Cli {
    /// Storage backend to use
    #[arg(long, env = "RGIT_STORAGE", default_value = "disk", global = true)]
    pub storage: StorageType,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new Git repository
    Init {
        /// The directory to initialize
        #[arg(default_value = ".")]
        path: String,
    },
    /// Add file contents to the index
    Add {
        /// Files to add
        #[arg(required = true)]
        files: Vec<String>,
    },
    /// Show the working tree status
    Status {
        /// Show short, machine‑readable output
        #[arg(long)]
        short: bool,
    },
    /// Show commit logs
    Log {
        /// Show each commit on one line (hash + subject)
        #[arg(long)]
        oneline: bool,
        /// Print a simple graph (asterisk per commit)
        #[arg(long)]
        graph: bool,
        /// Limit number of commits displayed
        #[arg(short = 'n', long = "max", default_value = "0")]
        max: usize,
    },
    /// Record changes to the repository
    Commit {
        /// Commit message
        #[arg(short, long)]
        message: String,
    },
    /// Clone a repository into a new directory
    Clone {
        /// The repository url
        url: String,
        /// The directory to clone into
        path: Option<String>,
    },
    /// List, create, or delete branches
    Branch {
        /// Name of the branch
        name: Option<String>,
        /// Delete the branch
        #[arg(short = 'd', short_alias = 'D', long)]
        delete: bool,
    },
    /// Create, list, delete a tag object
    Tag {
        /// Name of the tag
        name: Option<String>,
        /// Delete the tag
        #[arg(short = 'd', short_alias = 'D', long)]
        delete: bool,
        /// Create an annotated tag
        #[arg(short = 'a', long)]
        annotate: bool,
        /// Tag message
        #[arg(short = 'm', long)]
        message: Option<String>,
    },
    /// Switch branches or restore working tree files
    Checkout {
        /// Branch to checkout
        target: String,
        /// Create a new branch
        #[arg(short = 'b')]
        create: bool,
    },
    /// Reset current HEAD to the specified state
    Reset {
        /// The commit to reset to
        target: Option<String>,
        /// Soft reset: do not touch index or working tree
        #[arg(long)]
        soft: bool,
        /// Hard reset: reset index and working tree
        #[arg(long)]
        hard: bool,
    },
    /// Join two or more development histories together
    Merge {
        /// Commits to merge into our branch
        target: String,
    },
    /// Remove files from the working tree and from the index
    Rm {
        /// Files to remove
        files: Vec<String>,
    },
    /// Show changes between commits, commit and working tree, etc
    Diff,
    /// Stash the changes in a dirty working directory away
    Stash {
        #[arg(default_value = "save")]
        action: String,
        /// Message for the stash
        #[arg(short, long)]
        message: Option<String>,
    },
}

#[derive(Clone, Debug, ValueEnum)]
pub enum StorageType {
    /// 纯内存存储，数据仅存在于进程中，关闭即销毁 (默认供测试使用)
    Memory,
    /// 兼容原生 Git 的物理磁盘存储，会在当前目录生成完整的 .git 结构
    Disk,
    /// (实验性) 基于 KV 数据库优化的存储架构，为极速索引准备
    Kv,
}
