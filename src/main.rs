mod api;
mod app;
mod cache;
mod cli;
mod commands;
mod completion;
mod config;
mod models;
mod view;
use anyhow::Result;
use clap::{CommandFactory, Parser};
use cli::Cli;

fn main() -> Result<()> {
    // Handles `COMPLETE=<shell> jtime ...` (shell completion) and exits.
    clap_complete::CompleteEnv::with_factory(Cli::command).complete();

    let cli = Cli::parse();
    let app = app::App::new()?;
    app.run(&cli)
}
