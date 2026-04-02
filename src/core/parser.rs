//! parser.rs - Parses tree-formatted text into a Vec<TreeNode>.
//! Supports both "tree" command output (├── └── │) and simple indented text.

use super::tree_node::TreeNode;

// -------------------------------------------- Public API --------------------------------------------

/// Parses the raw text input into a list of `TreeNode`s.
///
/// Supports two formats:
/// 1. `tree`-style with box-drawing characters (├── └── │)
/// 2. Simple indentation (spaces or tabs)
pub fn parse_tree(input: &str) -> Vec<TreeNode> {
    let lines: Vec<&str> = input.lines().collect();
    let mut nodes = Vec::new();

    for line in &lines {
        if let Some(node) = parse_line(line) {
            nodes.push(node);
        }
    }

    // Post-process: mark nodes as directories if they have deeper children following
    mark_implicit_dirs(&mut nodes);

    nodes
}

// -------------------------------------------- Internal --------------------------------------------

/// Parses a single line into a TreeNode, or None if the line is empty/whitespace.
fn parse_line(line: &str) -> Option<TreeNode> {
    if line.trim().is_empty() {
        return None;
    }

    // Detect if the line uses tree-drawing characters
    let has_tree_chars = line.contains("├")
        || line.contains("└")
        || line.contains("├─")
        || line.contains("└─")
        || line.contains("│");

    if has_tree_chars {
        parse_tree_line(line)
    } else {
        parse_indented_line(line)
    }
}

/// Parses a line with tree-drawing characters (├── └── │).
fn parse_tree_line(line: &str) -> Option<TreeNode> {
    //todo: change the comment
    // Calculate depth by counting "│   " and connector positions.
    // Each level of depth is typically represented by "│   " (4 chars) or "    " (4 chars).
    // //
    // Example depths:
    //   "├── file.go"          → depth 0
    //   "│   ├── sub.go"       → depth 1
    //   "│   │   └── deep.go"  → depth 2

    let depth = calculate_tree_depth(line);

    // Extract the name: everything after the last "── "
    let name = extract_name_after_connector(line)?;

    let is_dir = name.ends_with('/');
    let clean_name = name.trim_end_matches('/').to_string();

    if clean_name.is_empty() {
        return None;
    }

    Some(TreeNode {
        name: clean_name,
        depth,
        is_dir,
    })
}

/// Calculates depth from tree-drawing prefix.
fn calculate_tree_depth(line: &str) -> usize {
    let mut depth = 0;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        match chars[i] {
            '│' | '├' | '└' => {
                // Check if this is a connector (├── or └──) — that means we found the item
                if chars[i] == '├' || chars[i] == '└' {
                    return depth;
                }
                // Otherwise it's │ — part of the depth prefix
                // Skip the "│   " segment (│ + 3 spaces typically)
                depth += 1;
                i += 1;
                // Skip trailing spaces after │
                while i < chars.len() && chars[i] == ' ' {
                    i += 1;
                }
            }
            ' ' => {
                // Could be the spaces in "    " (indent without │)
                let mut spaces = 0;
                while i < chars.len() && chars[i] == ' ' {
                    spaces += 1;
                    i += 1;
                }
                if spaces >= 2 {
                    depth += spaces / 4;
                }
            }
            _ => break,
        }
    }

    depth
}

/// Extracts the file/folder name from after the last "── " connector.
fn extract_name_after_connector(line: &str) -> Option<String> {
    // Look for "── " which appears after ├ or └
    if let Some(pos) = line.rfind("── ") {
        let name = line[(pos + "── ".len())..].trim();
        if name.is_empty() {
            None
        } else {
            Some(name.to_string())
        }
    } else {
        // Fallback: might be the root line like "treegotchi/"
        let trimmed = line.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}

/// Parses a line using simple indentation (spaces/tabs).
fn parse_indented_line(line: &str) -> Option<TreeNode> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    // Calculate depth from leading whitespace
    let leading_spaces = line.len() - line.trim_start().len();
    let depth = leading_spaces / 2; // 2 spaces per indent level

    let is_dir = trimmed.ends_with('/');
    let clean_name = trimmed.trim_end_matches('/').to_string();

    if clean_name.is_empty() {
        return None;
    }

    Some(TreeNode {
        name: clean_name,
        depth,
        is_dir,
    })
}

/// Marks nodes as directories if they have children at a deeper level.
fn mark_implicit_dirs(nodes: &mut [TreeNode]) {
    for i in 0..nodes.len() {
        if !nodes[i].is_dir {
            // Check if the next node is deeper → this must be a directory
            if let Some(next) = nodes.get(i + 1)
                && next.depth > nodes[i].depth
            {
                nodes[i].is_dir = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_indented() {
        let input = "myproject/\n  src/\n    main.rs\n  Cargo.toml";
        let nodes = parse_tree(input);

        assert_eq!(nodes.len(), 4);
        assert_eq!(nodes[0].name, "myproject");
        assert!(nodes[0].is_dir);
        assert_eq!(nodes[0].depth, 0);

        assert_eq!(nodes[1].name, "src");
        assert!(nodes[1].is_dir);
        assert_eq!(nodes[1].depth, 1);

        assert_eq!(nodes[2].name, "main.rs");
        assert!(!nodes[2].is_dir);
        assert_eq!(nodes[2].depth, 2);

        assert_eq!(nodes[3].name, "Cargo.toml");
        assert!(!nodes[3].is_dir);
        assert_eq!(nodes[3].depth, 1);
    }

    #[test]
    fn test_parse_tree_style() {
        let input = "project/\n├── src/\n│   └── main.rs\n└── README.md";
        let nodes = parse_tree(input);

        assert_eq!(nodes.len(), 4);
        assert_eq!(nodes[0].name, "project");
        assert!(nodes[0].is_dir);

        assert_eq!(nodes[1].name, "src");
        assert!(nodes[1].is_dir);
        assert_eq!(nodes[1].depth, 0);

        assert_eq!(nodes[2].name, "main.rs");
        assert!(!nodes[2].is_dir);
        assert_eq!(nodes[2].depth, 1);

        assert_eq!(nodes[3].name, "README.md");
        assert!(!nodes[3].is_dir);
        assert_eq!(nodes[3].depth, 0);
    }

    #[test]
    fn test_empty_input() {
        let nodes = parse_tree("");
        assert!(nodes.is_empty());
    }

    #[test]
    fn test_implicit_dir_detection() {
        let input = "root\n  child.txt";
        let nodes = parse_tree(input);

        assert_eq!(nodes.len(), 2);
        assert!(nodes[0].is_dir); // root should be detected as dir
    }
}
