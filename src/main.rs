mod config;
mod engine;
mod gui;
mod registry;
mod telemetry;
mod ui;

use crate::config::ConfigLoader;
use crate::engine::HyperPrompt;
use crate::gui::WelcomeGui;
use crate::registry::CommandRegistry;
use crate::telemetry::TelemetryCollector;
use clap::Parser;
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(
    name = "hyperprompt",
    version,
    about = "HyperPrompt CLI",
    disable_help_subcommand = true
)]
struct Cli {
    /// Launch the welcome GUI before entering the prompt
    #[arg(long)]
    gui: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();

    let cli = Cli::parse();
    let config_loader = ConfigLoader::default();
    let config = config_loader.load().await?;

    tracing::info!(version = %env!("CARGO_PKG_VERSION"), "hyperprompt starting");

    if cli.gui || config.gui.show_on_launch {
        let mut gui = WelcomeGui::new(CommandRegistry::load(), &config.gui);
        let telemetry = TelemetryCollector::default();
        let snapshot = telemetry.snapshot().await;
        if let Err(err) = gui.run(&snapshot) {
            tracing::warn!(error = %err, "welcome gui exited with error");
        }
    }

    let config_path = config_loader.config_path().to_path_buf();
    HyperPrompt::new(config, config_path).run().await
}

fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .compact()
        .init();
}
