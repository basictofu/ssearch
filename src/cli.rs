use clap;

/// A semantic search utility: filter lines by natural language similarity
#[derive(Debug, clap::Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Initial query, defaults to empty string
    #[arg(long, default_value = None)]
    pub query: Option<String>,

    /// Output json data (for scripts)
    #[arg(long, default_value = "false")]
    pub json: bool,
}
