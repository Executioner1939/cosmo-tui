use clap::Parser;

/// NASA terminal dashboard.
#[derive(Debug, Parser)]
#[command(name = "cosmo", version, about, long_about = None)]
pub struct Cli {
    /// Use NASA's rate-limited DEMO_KEY instead of your own key.
    #[arg(long)]
    pub use_demo_key: bool,

    /// Forget the saved API key and prompt for a new one.
    #[arg(long)]
    pub reset_key: bool,

    /// Auto-refresh interval in seconds (minimum 30).
    #[arg(long, default_value_t = 300)]
    pub refresh: u64,
}
