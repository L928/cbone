/// Remove line comments from CMake content (reusable for all parsing functions)
fn remove_comments(content: &str) -> String {
    let mut cleaned = String::with_capacity(content.len());
    for line in content.lines() {
        let no_comment = line.split('#').next().unwrap_or("");
        cleaned.push_str(no_comment);
        cleaned.push('\n');
    }
    cleaned
}

/// AST node types for CMake declarations
#[derive(Debug, Clone, PartialEq)]
pub enum CMakeNode {
    AddSubdirectory(String),
    AddExecutable { name: String, sources: Vec<String> },
    AddLibrary { name: String, sources: Vec<String> },
    TargetLinkLibraries { target: String, dependencies: Vec<String> },
}

/// Represents a parsed CMakeLists.txt file
#[derive(Debug, Clone, PartialEq)]
pub struct CMakeFile {
    pub path: std::path::PathBuf,
    pub nodes: Vec<CMakeNode>,
}

/// Very small, first-step parser: find `add_subdirectory(...)` calls and return
/// their first argument as a raw string.
///
/// Notes (for now):
/// - Not a full CMake parser.
/// - Strips `#` line comments.
/// - Accepts whitespace and multiline calls.
pub fn find_add_subdirectory_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();

    let cleaned = remove_comments(input);

    let haystack = cleaned;
    let needle = "add_subdirectory";
    let mut i = 0;
    while let Some(pos) = haystack[i..].find(needle) {
        let start = i + pos + needle.len();
        // Skip whitespace
        let mut j = start;
        while haystack.as_bytes().get(j).is_some_and(|b| b.is_ascii_whitespace()) {
            j += 1;
        }
        // Expect '('
        if haystack.as_bytes().get(j) != Some(&b'(') {
            i = start;
            continue;
        }
        j += 1;
        // Skip whitespace after '('
        while haystack.as_bytes().get(j).is_some_and(|b| b.is_ascii_whitespace()) {
            j += 1;
        }
        // Read first argument until whitespace or ')'
        let arg_start = j;
        while let Some(b) = haystack.as_bytes().get(j) {
            if b.is_ascii_whitespace() || *b == b')' {
                break;
            }
            j += 1;
        }
        if j > arg_start {
            out.push(haystack[arg_start..j].trim().to_string());
        }
        i = j;
    }

    out
}

fn unquote_arg(arg: &str) -> &str {
    let arg = arg.trim();
    arg.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| arg.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(arg)
}

/// Parse `add_subdirectory(<arg>)` calls and return the *relative* directory
/// argument as a path.
///
/// This keeps output environment-independent. You can later join it with the
/// (possibly-absolute) root directory only when you need to read files.
pub fn find_add_subdirectory_rel_dirs(cmakelists_content: &str) -> Vec<std::path::PathBuf> {
    find_add_subdirectory_args(cmakelists_content)
        .into_iter()
        .map(|a| std::path::PathBuf::from(unquote_arg(&a)))
        .collect()
}

/// Parse `add_executable(<name> <sources>...)` calls and return the executable name and sources.
pub fn find_add_executable_info(input: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();

    let cleaned = remove_comments(input);

    let haystack = cleaned;
    let needle = "add_executable";
    let mut i = 0;
    while let Some(pos) = haystack[i..].find(needle) {
        let start = i + pos + needle.len();
        // Skip whitespace
        let mut j = start;
        while haystack.as_bytes().get(j).is_some_and(|b| b.is_ascii_whitespace()) {
            j += 1;
        }
        // Expect '('
        if haystack.as_bytes().get(j) != Some(&b'(') {
            i = start;
            continue;
        }
        j += 1;
        // Skip whitespace after '('
        while haystack.as_bytes().get(j).is_some_and(|b| b.is_ascii_whitespace()) {
            j += 1;
        }
        
        // Read executable name
        let name_start = j;
        while let Some(b) = haystack.as_bytes().get(j) {
            if b.is_ascii_whitespace() || *b == b')' {
                break;
            }
            j += 1;
        }
        if j > name_start {
            let name = haystack[name_start..j].trim().to_string();
            
            // Skip whitespace and read sources
            while haystack.as_bytes().get(j).is_some_and(|b| b.is_ascii_whitespace()) {
                j += 1;
            }
            
            let mut sources = Vec::new();
            let mut source_start = j;
            while let Some(b) = haystack.as_bytes().get(j) {
                if *b == b')' {
                    break;
                }
                if b.is_ascii_whitespace() {
                    if j > source_start && !haystack[source_start..j].trim().is_empty() {
                        sources.push(haystack[source_start..j].trim().to_string());
                    }
                    source_start = j + 1;
                }
                j += 1;
            }
            
            // Add last source if exists
            if j > source_start && !haystack[source_start..j].trim().is_empty() {
                sources.push(haystack[source_start..j].trim().to_string());
            }
            
            out.push((name, sources));
        }
        i = j;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::{find_add_subdirectory_args, find_add_subdirectory_rel_dirs, CMakeNode, find_add_executable_info};
    use std::path::Path;

    #[test]
    fn finds_simple_calls() {
        let s = r#"
add_subdirectory(src)
add_subdirectory(tests)
"#;
        assert_eq!(
            find_add_subdirectory_args(s),
            vec!["src".to_string(), "tests".to_string()]
        );
    }

    #[test]
    fn ignores_comments() {
        let s = r#"
# add_subdirectory(ignored)
add_subdirectory(real) # trailing comment
"#;
        assert_eq!(find_add_subdirectory_args(s), vec!["real".to_string()]);
    }

    #[test]
    fn supports_whitespace_and_newlines() {
        let s = r#"
add_subdirectory(
    third_party
)
"#;
        assert_eq!(find_add_subdirectory_args(s), vec!["third_party".to_string()]);
    }

    #[test]
    fn parses_and_returns_relative_dirs() {
        let s = "add_subdirectory(src)\nadd_subdirectory(\"third_party\")\n";
        let dirs = find_add_subdirectory_rel_dirs(s);
        assert_eq!(
            dirs,
            vec![
                Path::new("src").to_path_buf(),
                Path::new("third_party").to_path_buf()
            ]
        );
    }

    #[test]
    fn builds_dependency_tree_from_multiple_cmake_files() {
        let root_content = r#"
add_subdirectory(src)
add_subdirectory(tests)
"#;
        
        // For now, just test that we can extract subdirectories from root
        let subs = find_add_subdirectory_rel_dirs(root_content);
        assert_eq!(subs.len(), 2);
        assert_eq!(subs[0], Path::new("src"));
        assert_eq!(subs[1], Path::new("tests"));
    }

    #[test]
    fn creates_ast_nodes_for_cmake_declarations() {
        let node = CMakeNode::AddSubdirectory("src".to_string());
        assert_eq!(node, CMakeNode::AddSubdirectory("src".to_string()));
        
        let exec_node = CMakeNode::AddExecutable {
            name: "main_app".to_string(),
            sources: vec!["main.cpp".to_string()],
        };
        assert_eq!(exec_node, CMakeNode::AddExecutable {
            name: "main_app".to_string(),
            sources: vec!["main.cpp".to_string()],
        });
    }

    #[test]
    fn finds_simple_executable() {
        let s = r#"
add_executable(my_app main.cpp)
"#;
        assert_eq!(
            find_add_executable_info(s),
            vec![("my_app".to_string(), vec!["main.cpp".to_string()])]
        );
    }

    #[test]
    fn finds_executable_with_multiple_sources() {
        let s = r#"
add_executable(my_app main.cpp utils.cpp helpers.cpp)
"#;
        assert_eq!(
            find_add_executable_info(s),
            vec![("my_app".to_string(), vec!["main.cpp".to_string(), "utils.cpp".to_string(), "helpers.cpp".to_string()])]
        );
    }
}
