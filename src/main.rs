use clap::Parser;

use crate::{app::App, cli::Args};

mod app;
mod cli;
mod config;
mod error;
mod logging;
mod server;

fn main() {
    if let Err(err) = App::run(Args::parse()) {
        eprintln!("{err}");
        std::process::exit(-1);
    }
}
