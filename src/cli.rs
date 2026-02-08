use std::path::PathBuf;
use clap::Parser;

/// Command-line options for cbone.
#[derive(Debug, Parser)]
#[command(name = "cbone")]
#[command(about = "cbone - cmake backbone", long_about = None)]
pub struct Cli {
    /// Path to the root directory (containing CMakeLists.txt).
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

    /// Enforce project rules (placeholder for now).
    pub fn validate(&self) -> anyhow::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Cli;

    #[test]
    fn parses_root_dir() {
        let args = ["prog", "my_project"];
        let cli = Cli::parse_from(args);

        assert_eq!(cli.root_dir.to_string_lossy(), "my_project");
    }

    #[test]
    fn allows_absolute_root_dir() {
        // Keep this OS-independent.
        // On Windows: "C:\\x" absolute; on Unix: "/x" absolute.
        let abs = if cfg!(windows) { "C:\\x" } else { "/x" };
        let cli = Cli::parse_from(["prog", abs]);
        assert!(cli.validate().is_ok());
    }
}