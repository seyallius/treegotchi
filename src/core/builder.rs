//! builder.rs - Builds the actual folder/file structure on disk from parsed nodes.

use super::tree_node::{BuildStats, TreeNode};
use std::{
    fs::{self, File},
    io,
    path::PathBuf,
};

// -------------------------------------------- Public API --------------------------------------------

/// Creates folders and files on disk based on parsed tree nodes.
pub fn build_structure(base_path: &str, nodes: &[TreeNode]) -> io::Result<BuildStats> {
    let mut stats = BuildStats::default();

    // Stack representing current directory path by depth
    let mut stack: Vec<PathBuf> = Vec::new();

    let base = PathBuf::from(base_path);

    for node in nodes {
        while stack.len() > node.depth {
            stack.pop();
        }

        let mut current_path = if let Some(parent) = stack.last() {
            parent.clone()
        } else {
            base.clone()
        };

        current_path.push(&node.name);

        if node.is_dir {
            fs::create_dir_all(&current_path)?;
            stats.folders_created += 1;

            stack.push(current_path);
        } else {
            if let Some(parent) = current_path.parent() {
                fs::create_dir_all(parent)?;
            }

            File::create(&current_path)?;
            stats.files_created += 1;
        }
    }

    Ok(stats)
}
