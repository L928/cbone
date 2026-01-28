use clap::Parser;

#[derive(Parser)]
struct Cli {
    /// The path to the file to base CMakeLists.txt of the project
    root_file_path: std::path::PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pattern = "add_subdirectory"; // a string slice pointing to that literal
    let args = Cli::parse();
    let content = std::fs::read_to_string(
        r"\\wsl.localhost\Ubuntu-24.04\home\robi\robi\WORK_REPOS\SNOWFLAKE\CMakeLists.txt"
    )?;

    // todo: should use something like a BufReader instead of read_to_string(),
    //      to not get the whole file into memory at once.

    for line in content.lines() {
        //println!("--");
        if line.contains(&pattern) {
            println!("{}", line);
        }
    }

    println!("root_file_path: {:?}", args.root_file_path);
    Ok(()) // an empty ok Result of type Box<dyn std::error::Error>>
}
