use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rustgit-cmd")]
#[command(about = "A basic Git client built on rustgit", long_about = None)]
pub struct Cli {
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
        
        /// Storage backend to use (memory, disk, kv)
        #[arg(long, env = "RGIT_STORAGE", default_value = "disk")]
        storage: String,
    },
    /// Clone a repository into a new directory
    Clone {
        /// The repository url
        url: String,
        /// The directory to clone into
        path: Option<String>,
    },
}
