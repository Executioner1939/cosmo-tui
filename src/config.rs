use std::path::PathBuf;

use color_eyre::eyre::Result;
use serde::{Deserialize, Serialize};

use crate::cli::Cli;

const MIN_REFRESH_SECONDS: u64 = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub api_key: String,
    pub refresh_interval_seconds: u64,
}

impl Config {
    /// Phase-1 stub: full key-prompt + on-disk persistence (matching
    /// `src/cosmo/config.py`) lands in phase 2 alongside `NasaClient`.
    pub async fn load_or_init(args: &Cli) -> Result<Self> {
        let api_key = if args.use_demo_key {
            "DEMO_KEY".into()
        } else {
            std::env::var("NASA_API_KEY").unwrap_or_else(|_| "DEMO_KEY".into())
        };
        Ok(Self {
            api_key,
            refresh_interval_seconds: args.refresh.max(MIN_REFRESH_SECONDS),
        })
    }

    #[allow(dead_code)]
    pub fn config_path() -> Option<PathBuf> {
        let dirs = directories::ProjectDirs::from("io", "cosmo", "cosmo")?;
        Some(dirs.config_dir().join("config.json"))
    }
}
