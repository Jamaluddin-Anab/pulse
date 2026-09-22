use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
pub(super) struct Args {
    #[arg(short, long)]
    pub(super) config: Option<PathBuf>,
}
