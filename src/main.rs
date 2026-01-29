use anyhow::Result;
use clap::Parser;
use cbone::cmake::build_project_structure_from_fs;
use cbone::cli::Cli;
use cbone::tree::render_ascii_tree;

fn main() -> Result<()> {
    let args = Cli::parse();
    args.validate()?;
    
    let project = build_project_structure_from_fs(&args.root_dir)?;
    let tree_output = render_ascii_tree(&project);
    
    println!("{}", tree_output);
    
    Ok(())
}