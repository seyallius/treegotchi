//! toolbar.rs - Top toolbar with action buttons (pick directory, build).

use crate::core::{builder::build_structure, tree_node::TreeNode};
use dioxus::prelude::*;

// -------------------------------------------- Public API --------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct ToolbarProps {
    pub target_path: Signal<Option<String>>,
    pub raw_input: Signal<String>,
    pub parsed_nodes: Memo<Vec<TreeNode>>,
    pub status_msg: Signal<String>,
    pub status_is_error: Signal<bool>,
}

/// Top toolbar with "Pick Folder" and "Build" buttons.
#[component]
pub fn Toolbar(props: ToolbarProps) -> Element {
    let target_path = props.target_path;
    let mut raw_input = props.raw_input;
    let parsed_nodes = props.parsed_nodes;
    let mut status_msg = props.status_msg;
    let mut status_is_error = props.status_is_error;

    let has_nodes = !parsed_nodes.read().is_empty();
    let has_path = target_path.read().is_some();
    let can_build = has_nodes && has_path;

    rsx! {
        div { class: "toolbar",
            div { class: "toolbar-title", "🌱 treegotchi" }
            div { class: "toolbar-actions",
                button {
                    class: "btn",
                    onclick: move |_| {
                        pick_folder(target_path, status_msg, status_is_error);
                    },
                    "📂 Pick Folder"
                }
                button {
                    class: "btn",
                    onclick: move |_| {
                        load_example(&mut raw_input);
                    },
                    "📋 Example"
                }
                button {
                    class: "btn btn-primary",
                    disabled: !can_build,
                    onclick: move |_| {
                        execute_build(
                            &parsed_nodes.read(),
                            &target_path.read(),
                            &mut status_msg,
                            &mut status_is_error,
                        );
                    },
                    "🌳 Build!"
                }
            }
        }
    }
}

// -------------------------------------------- Internal --------------------------------------------

/// Opens a native folder picker dialog.
fn pick_folder(
    mut target_path: Signal<Option<String>>,
    mut status_msg: Signal<String>,
    mut status_is_error: Signal<bool>,
) {
    // rfd::FileDialog is sync on desktop — fine for our use case
    let folder = rfd::FileDialog::new()
        .set_title("Choose output directory")
        .pick_folder();

    match folder {
        Some(path) => {
            let path_str = path.display().to_string();
            status_msg.set(format!("Output directory: {path_str}"));
            status_is_error.set(false);
            target_path.set(Some(path_str));
        }
        None => {
            status_msg.set("Folder selection cancelled.".to_string());
            status_is_error.set(false);
        }
    }
}

/// Loads an example tree into the editor.
fn load_example(raw_input: &mut Signal<String>) {
    raw_input.set(EXAMPLE_TREE.to_string());
}

/// Executes the build — creates folders and files on disk.
fn execute_build(
    nodes: &[TreeNode],
    target_path: &Option<String>,
    status_msg: &mut Signal<String>,
    status_is_error: &mut Signal<bool>,
) {
    let Some(base_path) = target_path.as_deref() else {
        status_msg.set("No output directory selected!".to_string());
        status_is_error.set(true);
        return;
    };

    match build_structure(base_path, nodes) {
        Ok(stats) => {
            status_msg.set(format!(
                "✅ Built! {} folders, {} files created at {}",
                stats.folders_created, stats.files_created, base_path
            ));
            status_is_error.set(false);
        }
        Err(e) => {
            status_msg.set(format!("❌ Build failed: {e}"));
            status_is_error.set(true);
        }
    }
}

const EXAMPLE_TREE: &str = r#"treegotchi/
├── Cargo.lock
├── Cargo.toml
├── justfile
├── README.md
└── src
    ├── app.rs
    ├── components
    │   ├── editor_panel.rs
    │   ├── mod.rs
    │   ├── preview_panel.rs
    │   ├── status_bar.rs
    │   └── toolbar.rs
    ├── core
    │   ├── builder.rs
    │   ├── mod.rs
    │   ├── parser.rs
    │   └── tree_node.rs
    └── main.rs

# Or use this one:
treegotchi/
  src/
    main.rs
    app.rs
    components/
        editor_panel.rs
        mod.rs
        preview_panel.rs
        status_bar.rs
        toolbar.rs
    core/
        builder.rs
        mod.rs
        parser.rs
        tree_node.rs
Cargo.toml
Cargo.lock
justfile
README.md
"#;
