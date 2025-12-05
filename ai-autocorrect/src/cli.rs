use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "autocorrect",
    version,
    about = "AI-Enhanced C Language Error Detection & Auto-Correction System",
    long_about = "A high-speed static analysis tool for C using MCP servers.\n\
                  Features sub-10ms latency with deterministic error detection."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Configuration file path
    #[arg(short, long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Analyze a C source file
    Analyze {
        /// Path to the C file to analyze
        file: PathBuf,

        /// Output report file (optional, prints to console if not specified)
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,

        /// Automatically fix issues (high confidence only)
        #[arg(long)]
        fix: bool,

        /// Preview fixes without applying them
        #[arg(long)]
        fix_preview: bool,

        /// Minimum confidence for auto-fix (default: 90)
        #[arg(long, default_value = "90")]
        min_confidence: u8,

        /// Interactive mode: confirm each fix
        #[arg(long, short)]
        interactive: bool,

        /// Fix only specific category (security, memory, syntax, formatting)
        #[arg(long)]
        category: Option<String>,

        /// Enable tutor mode with extended explanations
        #[arg(long)]
        tutor: bool,

        /// Output in JSON format (for VS Code extension)
        #[arg(long)]
        json: bool,
    },

    /// Watch a directory for changes and analyze automatically
    Watch {
        /// Directory path to watch
        path: PathBuf,
    },

    /// Print version information
    Version,

    /// Start dashboard server
    Server {
        /// Port to listen on (default: 3030)
        #[arg(short, long, default_value = "3030")]
        port: u16,
    },

    /// Educational tutor commands
    Tutor {
        #[command(subcommand)]
        command: TutorCommands,
    },
}

#[derive(Subcommand)]
pub enum TutorCommands {
    /// Show your learning progress
    Progress,
    
    /// View your achievements
    Achievements,
    
    /// Learn about a specific rule
    Learn {
        /// Rule ID to learn about (e.g., STR31-C)
        rule_id: String,
    },
}
