use anyhow::Result;
use clap::Parser;
use cbone::cmake::find_add_subdirectory_args;
use cbone::cmakelists_path;
use cbone::cli::Cli;

fn main() -> Result<()> {
    let args = Cli::parse();
    println!("root_dir: {:?}", args.root_dir);
    let cmakelists = cmakelists_path(&args.root_dir);
    println!("CMakeLists.txt: {:?}", cmakelists);

    let content = std::fs::read_to_string(&cmakelists)?;
    let subs = find_add_subdirectory_args(&content);
    for s in subs {
        println!("subdir: {s}");
    }
    Ok(())
}