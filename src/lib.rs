pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn cmakelists_path(root_dir: &std::path::Path) -> std::path::PathBuf {
    root_dir.join("CMakeLists.txt")
}

pub mod cmake;
pub mod cli;
pub mod tree;

#[cfg(test)]
mod tests {
    use super::{add, cmakelists_path};
    use std::path::Path;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn cmakelists_path_appends_filename() {
        let p = cmakelists_path(Path::new("my_project"));
        assert_eq!(p, Path::new("my_project").join("CMakeLists.txt"));
    }
}