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

/// Represents a complete CMake project structure
#[derive(Debug, Clone, PartialEq)]
pub struct CMakeProject {
    pub root_file: CMakeFile,
    pub sub_files: std::collections::HashMap<std::path::PathBuf, CMakeFile>,
}

/// Build a complete project structure by recursively parsing CMakeLists.txt files
pub fn build_project_structure(root_content: &str) -> CMakeProject {
    let root_file = parse_cmake_file(root_content);
    let sub_files = std::collections::HashMap::new();
    
    // For now, just create the structure without actual file I/O
    // We'll add recursive parsing in the next step
    CMakeProject {
        root_file,
        sub_files,
    }
}

/// Build a complete project structure by recursively parsing CMakeLists.txt files from filesystem
pub fn build_project_structure_from_fs(root_dir: &std::path::Path) -> anyhow::Result<CMakeProject> {
    let cmakelists_path = root_dir.join("CMakeLists.txt");
    let root_content = std::fs::read_to_string(&cmakelists_path)?;
    let root_file = parse_cmake_file(&root_content);
    let mut sub_files = std::collections::HashMap::new();
    
    // Parse subdirectories
    for node in &root_file.nodes {
        if let CMakeNode::AddSubdirectory(subdir) = node {
            let sub_path = root_dir.join(subdir).join("CMakeLists.txt");
            if sub_path.exists() {
                let sub_content = std::fs::read_to_string(&sub_path)?;
                let sub_file = parse_cmake_file(&sub_content);
                let relative_path = std::path::PathBuf::from(format!("{}/CMakeLists.txt", subdir));
                sub_files.insert(relative_path, sub_file);
            }
        }
    }
    
    Ok(CMakeProject {
        root_file,
        sub_files,
    })
}

/// Represents a parsed CMakeLists.txt file
#[derive(Debug, Clone, PartialEq)]
pub struct CMakeFile {
    pub path: std::path::PathBuf,
    pub nodes: Vec<CMakeNode>,
}

/// Parse CMake content into AST structure
pub fn parse_cmake_file(content: &str) -> CMakeFile {
    let mut nodes = Vec::new();
    let cleaned = remove_comments(content);
    
    // Parse add_subdirectory calls
    for subdir in find_add_subdirectory_args(&cleaned) {
        nodes.push(CMakeNode::AddSubdirectory(subdir));
    }
    
    // Parse add_executable calls
    for (name, sources) in find_add_executable_info(&cleaned) {
        nodes.push(CMakeNode::AddExecutable { name, sources });
    }
    
    // Parse add_library calls (reuse executable logic for now)
    for (name, sources) in find_add_library_info(&cleaned) {
        nodes.push(CMakeNode::AddLibrary { name, sources });
    }
    
    // Parse target_link_libraries calls
    for (target, deps) in find_target_link_libraries_info(&cleaned) {
        nodes.push(CMakeNode::TargetLinkLibraries { target, dependencies: deps });
    }
    
    CMakeFile {
        path: std::path::PathBuf::from("CMakeLists.txt"),
        nodes,
    }
}

/// Parse `add_library(<name> <sources>...)` calls and return the library name and sources.
pub fn find_add_library_info(input: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();

    let cleaned = remove_comments(input);

    let haystack = cleaned;
    let needle = "add_library";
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
        // Read library name until whitespace
        let name_start = j;
        while let Some(b) = haystack.as_bytes().get(j) {
            if b.is_ascii_whitespace() || *b == b')' {
                break;
            }
            j += 1;
        }
        if j > name_start {
            let name = haystack[name_start..j].trim().to_string();
            
            // Skip whitespace after name
            while haystack.as_bytes().get(j).is_some_and(|b| b.is_ascii_whitespace()) {
                j += 1;
            }
            
            // Read sources until ')'
            let mut sources = Vec::new();
            let source_start = j;
            while let Some(b) = haystack.as_bytes().get(j) {
                if *b == b')' {
                    if source_start < j {
                        let source_str = haystack[source_start..j].trim();
                        if !source_str.is_empty() {
                            sources.extend(source_str.split_whitespace().map(|s| s.to_string()));
                        }
                    }
                    break;
                }
                j += 1;
            }
            
            out.push((name, sources));
        }
        i = j;
    }

    out
}

/// Parse `target_link_libraries(<target> <dependencies>...)` calls and return the target and its dependencies.
pub fn find_target_link_libraries_info(input: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();

    let cleaned = remove_comments(input);

    let haystack = cleaned;
    let needle = "target_link_libraries";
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
        // Read target name until whitespace
        let name_start = j;
        while let Some(b) = haystack.as_bytes().get(j) {
            if b.is_ascii_whitespace() || *b == b')' {
                break;
            }
            j += 1;
        }
        if j > name_start {
            let target = haystack[name_start..j].trim().to_string();
            
            // Skip whitespace after target
            while haystack.as_bytes().get(j).is_some_and(|b| b.is_ascii_whitespace()) {
                j += 1;
            }
            
            // Read dependencies until ')'
            let mut dependencies = Vec::new();
            let dep_start = j;
            while let Some(b) = haystack.as_bytes().get(j) {
                if *b == b')' {
                    if dep_start < j {
                        let dep_str = haystack[dep_start..j].trim();
                        if !dep_str.is_empty() {
                            dependencies.extend(dep_str.split_whitespace().map(|s| s.to_string()));
                        }
                    }
                    break;
                }
                j += 1;
            }
            
            out.push((target, dependencies));
        }
        i = j;
    }

    out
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
    use super::{find_add_subdirectory_args, find_add_subdirectory_rel_dirs, CMakeNode, find_add_executable_info, parse_cmake_file, build_project_structure};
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
    fn parses_cmake_file_into_ast() {
        let content = r#"
add_subdirectory(src)
add_executable(main_app main.cpp)
add_library(utils utils.cpp)
"#;
        
        // This will drive our AST parsing implementation
        let cmake_file = parse_cmake_file(content);
        assert_eq!(cmake_file.nodes.len(), 3);
        assert_eq!(cmake_file.nodes[0], CMakeNode::AddSubdirectory("src".to_string()));
    }

    #[test]
    fn builds_recursive_dependency_tree() {
        let root_content = r#"
add_subdirectory(src)
add_executable(main_app main.cpp)
"#;
        let src_content = r#"
add_library(core core.cpp)
target_link_libraries(main_app core)
"#;
        
        let root_file = parse_cmake_file(root_content);
        let src_file = parse_cmake_file(src_content);
        
        // Test that we can build a tree structure
        assert_eq!(root_file.nodes.len(), 2);
        assert_eq!(src_file.nodes.len(), 2);
        assert!(matches!(src_file.nodes[1], CMakeNode::TargetLinkLibraries { .. }));
    }

    #[test]
    fn builds_complete_project_structure() {
        let root_content = r#"
add_subdirectory(src)
add_executable(main_app main.cpp)
"#;
        
        let project = build_project_structure(root_content);
        assert_eq!(project.root_file.nodes.len(), 2);
        assert!(matches!(project.root_file.nodes[0], CMakeNode::AddSubdirectory(_)));
        assert!(matches!(project.root_file.nodes[1], CMakeNode::AddExecutable { .. }));
        assert_eq!(project.sub_files.len(), 0); // No sub-files parsed yet
    }

    #[test]
    fn builds_recursive_project_with_mocked_subdirectories() {
        let root_content = r#"
add_subdirectory(src)
add_executable(main_app main.cpp)
"#;
        let src_content = r#"
add_library(core core.cpp)
add_executable(test test.cpp)
"#;
        
        // Mock the subdirectory content
        let mut project = build_project_structure(root_content);
        let src_path = std::path::PathBuf::from("src/CMakeLists.txt");
        project.sub_files.insert(src_path, parse_cmake_file(src_content));
        
        assert_eq!(project.root_file.nodes.len(), 2);
        assert_eq!(project.sub_files.len(), 1);
        assert!(project.sub_files.contains_key(&std::path::PathBuf::from("src/CMakeLists.txt")));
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
