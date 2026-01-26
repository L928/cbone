use clap::Parser;

#[derive(Parser)]
struct Cli {
    /// The path to the file to base CMakeLists.txt of the project
    root_file_path: std::path::PathBuf,
}

fn main() {
    let pattern = "add_subdirectory"; // a string slice pointing to that literal
    let args = Cli::parse();
    //let content = std::fs::read_to_string(&args.path).expect("could not read file");
    let content = std::fs::read_to_string(
        // "/home/robi/robi/WORK_REPOS/SNOWFLAKE/CMakeLists.txt"
        r"\\wsl.localhost\Ubuntu-24.04\home\robi\robi\WORK_REPOS\SNOWFLAKE\CMakeLists.txt"

        //&args.path
        ).expect("could not read file");


    for line in content.lines() {
        //println!("--");
        if line.contains(&pattern) {
            println!("{}", line);
        }
    }


    println!("root_file_path: {:?}", args.root_file_path)
}
