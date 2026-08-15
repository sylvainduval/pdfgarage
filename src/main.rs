mod cli;
mod commands;

use clap::Parser;
use cli::{Cli, Commands};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Merge { dir, output } => commands::merge::run(&dir, &output)?,
    }

    Ok(())
}