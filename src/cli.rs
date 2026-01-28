use std::path::PathBuf;
use clap::Parser;

/// Command-line options for cmake_doxygenator.
#[derive(Debug, Parser)]
pub struct Cli {
    /// Path to the root directory (containing CMakeLists.txt)
    pub root_dir: PathBuf,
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
    fn parses_root_dir() {
        let args = ["prog", "/path/to/project"];
        let cli = Cli::parse_from(args);

        assert_eq!(cli.root_dir.to_string_lossy(), "/path/to/project");
    }
}