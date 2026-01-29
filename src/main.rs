use anyhow::Result;
use clap::Parser;
use cbone::cmake::build_project_structure;
use cbone::cmakelists_path;
use cbone::cli::Cli;
use cbone::tree::render_ascii_tree;

fn main() -> Result<()> {
    let args = Cli::parse();
    args.validate()?;
    
    let cmakelists = cmakelists_path(&args.root_dir);
    let content = std::fs::read_to_string(&cmakelists)?;
    
    let project = build_project_structure(&content);
    let tree_output = render_ascii_tree(&project);
    
    println!("{}", tree_output);
    
    Ok(())
}