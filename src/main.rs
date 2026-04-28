mod action;
mod app;
mod cli;
mod config;
mod event;
mod ui;

use clap::Parser;
use color_eyre::eyre::{eyre, Result};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    let args = cli::Cli::parse();
    init_tracing()?;

    let cfg = config::Config::load_or_init(&args).await?;

    let mut terminal = ratatui::init();
    let result = app::App::new(cfg).run(&mut terminal).await;
    ratatui::restore();
    result
}

fn init_tracing() -> Result<()> {
    use tracing_subscriber::{fmt, EnvFilter};

    let dirs = directories::ProjectDirs::from("io", "cosmo", "cosmo")
        .ok_or_else(|| eyre!("could not resolve project directories"))?;
    let log_dir = dirs.cache_dir();
    std::fs::create_dir_all(log_dir)?;
    let log_path = log_dir.join("cosmo.log");
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;

    let filter = EnvFilter::try_from_env("COSMO_LOG")
        .unwrap_or_else(|_| EnvFilter::new("info"));

    fmt()
        .with_writer(file)
        .with_ansi(false)
        .with_env_filter(filter)
        .init();

    tracing::info!(log = %log_path.display(), "cosmo starting");
    Ok(())
}
