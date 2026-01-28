use std::path::PathBuf;
use clap::Parser;

/// Command-line options for cmake_doxygenator.
#[derive(Debug, Parser)]
pub struct Cli {
    /// Path to the root CMakeLists.txt
    pub root_file_path: PathBuf,
}

impl Cli {
    /// Helper for tests: parse from any iterator of arguments.
    pub fn parse_from<I, T>(itr: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        <Cli as Parser>::parse_from(itr)
    }
}

#[cfg(test)]
mod tests {
    use super::Cli;

    #[test]
    fn parses_root_file_path() {
        let args = ["prog", "CMakeLists.txt"];
        let cli = Cli::parse_from(args);

        assert_eq!(cli.root_file_path.to_string_lossy(), "CMakeLists.txt");
    }
}