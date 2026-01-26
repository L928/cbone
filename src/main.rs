use clap::Parser;

#[derive(Parser)]
struct Cli {
    /// The path to the file to base CMakeLists.txt of the project
    root_file_path: std::path::PathBuf,
}

fn main() {
    let args = Cli::parse();

    //let root_file_path = std::env::args().nth(1).expect("no root CMakeFile given");
    //let path = std::env::args().nth(2).expect("no path given");

    println!("root_file_path: {:?}", args.root_file_path)
}
