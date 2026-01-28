/// Very small, first-step parser: find `add_subdirectory(...)` calls and return
/// their first argument as a raw string.
///
/// Notes (for now):
/// - Not a full CMake parser.
/// - Strips `#` line comments.
/// - Accepts whitespace and multiline calls.
pub fn find_add_subdirectory_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();

    // Remove line comments (naive but good enough for first step).
    let mut cleaned = String::with_capacity(input.len());
    for line in input.lines() {
        let no_comment = line.split('#').next().unwrap_or("");
        cleaned.push_str(no_comment);
        cleaned.push('\n');
    }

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

#[cfg(test)]
mod tests {
    use super::{find_add_subdirectory_args, find_add_subdirectory_rel_dirs};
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
}
