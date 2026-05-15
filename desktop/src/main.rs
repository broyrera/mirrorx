use clap::Parser;

mod adb;
mod app;
mod config;
mod decoder;
mod error;
mod protocol;
mod renderer;
mod transport;

use config::{Cli, MirrorConfig};

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,wgpu_core=warn,wgpu_hal=warn,naga=warn")),
        )
        .init();

    let cli = Cli::parse();
    let cfg: MirrorConfig = cli.into();
    tracing::info!(?cfg, "starting mirrorx");

    app::run(cfg)
}
