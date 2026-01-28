use anyhow::Result;
use clap::Parser;
use cbone::cmake::find_add_subdirectory_rel_dirs;
use cbone::cmakelists_path;
use cbone::cli::Cli;

fn main() -> Result<()> {
    let args = Cli::parse();
    args.validate()?;
    // Output should be environment-independent: always relative.
    println!("root_dir: .");
    println!("CMakeLists.txt: CMakeLists.txt");

    let cmakelists = cmakelists_path(&args.root_dir);

    let content = std::fs::read_to_string(&cmakelists)?;
    let subs = find_add_subdirectory_rel_dirs(&content);
    for s in subs {
        println!("subdir_dir: {}", s.to_string_lossy());
    }
    Ok(())
}