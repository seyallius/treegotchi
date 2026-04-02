//! tree_node.rs - Data model for a parsed tree node (file or directory).

// -------------------------------------------- Public API --------------------------------------------

/// Represents a single node in the folder/file tree.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeNode {
    /// The name of the file or folder.
    pub name: String,
    /// Nesting depth (0 = root level).
    pub depth: usize,
    /// Whether this node is a directory (ends with `/` or has children).
    pub is_dir: bool,
}

/// Stats returned after building the structure.
#[derive(Debug, Clone, Default)]
pub struct BuildStats {
    pub folders_created: usize,
    pub files_created: usize,
}
