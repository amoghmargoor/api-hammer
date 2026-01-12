use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod cli;
mod collection;
mod environment;
mod git;
mod history;
mod http_client;
mod models;
mod ui;

use cli::CliCommand;

#[derive(Parser)]
#[command(name = "hammer")]
#[command(about = "A lightweight, git-friendly API testing tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Path to environment file
    #[arg(short, long, global = true)]
    env: Option<PathBuf>,

    /// Output format (json, yaml, pretty)
    #[arg(short, long, default_value = "pretty", global = true)]
    output: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Send an HTTP request
    Request {
        /// HTTP method (GET, POST, PUT, DELETE, etc.)
        method: String,
        /// URL to send request to
        url: String,
        /// Request body
        #[arg(short, long)]
        data: Option<String>,
        /// Headers in key:value format
        #[arg(short = 'H', long)]
        header: Vec<String>,
        /// Save request to collection
        #[arg(short, long)]
        save: Option<String>,
    },

    /// Manage collections
    Collection {
        #[command(subcommand)]
        action: CollectionAction,
    },

    /// Run a saved request from collection
    Run {
        /// Name of the request to run
        name: String,
        /// Collection file path
        #[arg(short, long, default_value = "collections/default.yaml")]
        collection: PathBuf,
    },

    /// Manage environments
    Env {
        #[command(subcommand)]
        action: EnvAction,
    },

    /// Show request history
    History {
        /// Number of entries to show
        #[arg(short, long, default_value_t = 10)]
        limit: usize,
    },

    /// Git integration commands
    Git {
        #[command(subcommand)]
        action: GitAction,
    },

    /// Launch interactive TUI
    Tui,
}

#[derive(Subcommand)]
enum CollectionAction {
    /// List all collections
    List,
    /// Show requests in a collection
    Show {
        /// Collection file path
        #[arg(default_value = "collections/default.yaml")]
        path: PathBuf,
    },
    /// Create a new collection
    New {
        /// Collection name
        name: String,
    },
    /// Diff collections between git commits
    Diff {
        /// Collection file path
        path: PathBuf,
        /// Git commit or branch to compare with
        #[arg(default_value = "HEAD")]
        commit: String,
    },
}

#[derive(Subcommand)]
enum EnvAction {
    /// List all environments
    List,
    /// Show environment variables
    Show {
        /// Environment name
        name: String,
    },
    /// Set an environment variable
    Set {
        /// Environment name
        env: String,
        /// Variable name
        key: String,
        /// Variable value
        value: String,
    },
    /// Switch to a different environment
    Use {
        /// Environment name
        name: String,
    },
}

#[derive(Subcommand)]
enum GitAction {
    /// Show git status of collections
    Status,
    /// Show diff of collections
    Diff,
    /// Initialize git repository for collections
    Init,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize history database
    history::init_db()?;

    // Load environment if specified
    if let Some(env_path) = &cli.env {
        environment::load_env_file(env_path)?;
    }

    match cli.command {
        Commands::Request { method, url, data, header, save } => {
            cli::handle_request(&method, &url, data, header, save, &cli.output).await?;
        }
        Commands::Collection { action } => {
            cli::handle_collection(action)?;
        }
        Commands::Run { name, collection } => {
            cli::run_saved_request(&name, &collection, &cli.output).await?;
        }
        Commands::Env { action } => {
            cli::handle_environment(action)?;
        }
        Commands::History { limit } => {
            cli::show_history(limit)?;
        }
        Commands::Git { action } => {
            cli::handle_git(action)?;
        }
        Commands::Tui => {
            ui::run_tui().await?;
        }
    }

    Ok(())
}