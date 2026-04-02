//! preview_panel.rs - Preview panel that renders the parsed tree visually.

use crate::core::tree_node::TreeNode;
use dioxus::prelude::*;

// -------------------------------------------- Public API --------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct PreviewPanelProps {
    pub parsed_nodes: Memo<Vec<TreeNode>>,
}

/// Right panel showing a colored preview of the parsed tree.
#[component]
pub fn PreviewPanel(props: PreviewPanelProps) -> Element {
    let nodes = props.parsed_nodes.read();

    rsx! {
        div { class: "preview-panel",
            div { class: "panel-header", "👀 Preview" }
            div { class: "preview-tree",
                if nodes.is_empty() {
                    div { class: "tree-empty", "Nothing to preview yet... feed me a tree! 🐣" }
                } else {
                    for (i, node) in nodes.iter().enumerate() {
                        {render_node(node, i)}
                    }
                }
            }
        }
    }
}

// -------------------------------------------- Internal --------------------------------------------

/// Renders a single tree node as a styled div.
fn render_node(node: &TreeNode, key: usize) -> Element {
    let indent = "│   ".repeat(node.depth);
    let icon = if node.is_dir { "📁" } else { "📄" };
    let class = if node.is_dir {
        "tree-folder"
    } else {
        "tree-file"
    };

    rsx! {
        div { key: "{key}",
            span { class: "tree-indent", "{indent}" }
            span { "{icon} " }
            span { class: "{class}", "{node.name}" }
        }
    }
}
