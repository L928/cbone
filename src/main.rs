use anyhow::Result;
use clap::Parser;
use cbone::cli::Cli;

fn main() -> Result<()> {
    let args = Cli::parse();
    println!("root_file_path: {:?}", args.root_file_path);
    Ok(())
}