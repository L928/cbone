use crate::cmake::{CMakeProject, CMakeNode};

/// Render a CMake project as an ASCII tree with box-drawing characters
pub fn render_ascii_tree(project: &CMakeProject) -> String {
    let mut output = String::new();
    output.push_str("┌─ CMakeLists.txt\n");
    
    for (i, node) in project.root_file.nodes.iter().enumerate() {
        let is_last = i == project.root_file.nodes.len() - 1;
        render_node(&mut output, node, "", is_last, 1);
    }
    
    output
}

fn render_node(output: &mut String, node: &CMakeNode, prefix: &str, is_last: bool, _depth: usize) {
    let connector = if is_last { "└─" } else { "├─" };
    
    match node {
        CMakeNode::AddSubdirectory(dir) => {
            output.push_str(&format!("{}{} 📁 {}\n", prefix, connector, dir));
        }
        CMakeNode::AddExecutable { name, sources } => {
            output.push_str(&format!("{}{} 🎯 {} (", prefix, connector, name));
            for (i, source) in sources.iter().enumerate() {
                if i > 0 { output.push_str(", "); }
                output.push_str(source);
            }
            output.push_str(")\n");
        }
        CMakeNode::AddLibrary { name, sources } => {
            output.push_str(&format!("{}{} 📚 {} (", prefix, connector, name));
            for (i, source) in sources.iter().enumerate() {
                if i > 0 { output.push_str(", "); }
                output.push_str(source);
            }
            output.push_str(")\n");
        }
        CMakeNode::TargetLinkLibraries { target, dependencies } => {
            output.push_str(&format!("{}{} 🔗 {} → ", prefix, connector, target));
            for (i, dep) in dependencies.iter().enumerate() {
                if i > 0 { output.push_str(", "); }
                output.push_str(dep);
            }
            output.push('\n');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmake::{CMakeFile, CMakeNode};

    #[test]
    fn renders_simple_project_tree() {
        let project = CMakeProject {
            root_file: CMakeFile {
                path: "CMakeLists.txt".into(),
                nodes: vec![
                    CMakeNode::AddSubdirectory("src".to_string()),
                    CMakeNode::AddExecutable {
                        name: "main_app".to_string(),
                        sources: vec!["main.cpp".to_string()],
                    },
                ],
            },
            sub_files: std::collections::HashMap::new(),
        };
        
        let tree = render_ascii_tree(&project);
        assert!(tree.contains("┌─ CMakeLists.txt"));
        assert!(tree.contains("📁 src"));
        assert!(tree.contains("🎯 main_app"));
    }
}
