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

/// Calculates the depth of a tree line by counting 4-character chunks before the connector.
///
/// ## Algorithm:
///
/// 1. Find the position of the connector (├ or └)
/// 2. Count how many 4-character chunks fit in the prefix before the connector
/// 3. Each chunk represents one level of nesting (e.g., "│   " or "    ")
///
/// Returns 0 for lines without connectors (root lines).
fn calculate_tree_depth(line: &str) -> usize {
    // Find connector position and prefix
    let Some(connector_pos) = line.find('├').or_else(|| line.find('└')) else {
        return 0;
    };

    if connector_pos == 0 {
        return 0;
    }
    let prefix = &line[..connector_pos]; // e.g., "│   " or "│   │   " or "│   └"

    // Analyze the prefix in fixed chunks
    let prefix_count = prefix.chars().count() / 4;
    prefix_count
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

#[cfg(test)]
mod tree_depth_tests {
    use super::calculate_tree_depth;

    fn run_tree_test(tree: &str, expected: &[usize]) {
        let lines: Vec<&str> = tree.lines().collect();
        assert_eq!(lines.len(), expected.len(), "test definition mismatch");

        for (i, line) in lines.iter().enumerate() {
            let line = *line;
            let depth = calculate_tree_depth(line);
            assert_eq!(
                depth, expected[i],
                "line {} failed: `{}` expected depth {} but got {}",
                i, line, expected[i], depth
            );
        }
    }

    // --------------------------------------------- Tests ---------------------------------------------

    #[test]
    fn simple_tree() {
        let tree = "\
project/
├── cmd/
│   └── main.go
├── pkg/
│   ├── parser/
│   │   └── parse.go
│   └── utils.go
└── README.md";

        let expected = [
            0, // project/ //todo: should return -1 -> not usize!
            0, // ├── cmd/
            1, // │   └── main.go
            0, // ├── pkg/
            1, // │   ├── parser/
            2, // │   │   └── parse.go
            1, // │   └── utils.go
            0, // └── README.md
        ];

        run_tree_test(tree, &expected);
    }

    #[test]
    fn branch_closing_spaces() {
        let tree = "\
root/
├── a/
│   └── a1.txt
└── b/
    └── b1.txt";

        let expected = [
            0, // root/
            0, // ├── a/
            1, // │   └── a1.tx
            0, // └── b/
            1, //     └── b1.txt"
        ];

        run_tree_test(tree, &expected);
    }

    #[test]
    fn deep_tree() {
        let tree = "\
repo/
├── src/
│   ├── core/
│   │   ├── engine/
│   │   │   └── engine.go
│   │   └── config.go
│   └── main.go
└── LICENSE";

        let expected = [
            0, // repo/
            0, // ├── src/
            1, // │   ├── core/
            2, // │   │   ├── engine/
            3, // │   │   │   └── engine.go
            2, // │   │   └── config.go
            1, // │   └── main.go
            0, // └── LICENSE"
        ];

        run_tree_test(tree, &expected);
    }

    #[test]
    fn mixed_pipes_and_spaces() {
        let tree = "\
workspace/
├── services/
│   ├── api/
│   │   └── server.go
│   └── worker/
│       └── job.go
└── scripts/
    └── deploy.sh";

        let expected = [
            0, // workspace/
            0, // ├── services/
            1, // │   ├── api/
            2, // │   │   └── server.go
            1, // │   └── worker/
            2, // │       └── job.go
            0, // └── scripts/
            1, //     └── deploy.sh"
        ];

        run_tree_test(tree, &expected);
    }

    #[test]
    fn very_deep() {
        let tree = "\
root/
├── a/
│   └── b/
│       └── c/
│           └── d/
│               └── e.txt";

        let expected = [
            0, // root/
            0, // ├── a/
            1, // │   └── b/
            2, // │       └── c/
            3, // │           └── d/
            4, // │               └── e.txt"
        ];

        run_tree_test(tree, &expected);
    }
}
