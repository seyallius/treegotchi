//! app.rs - Root UI component. Holds top-level state and composes all panels.

use crate::{
    components::{
        editor_panel::EditorPanel, preview_panel::PreviewPanel, status_bar::StatusBar,
        toolbar::Toolbar,
    },
    core::parser::parse_tree,
};
use dioxus::prelude::*;

// -------------------------------------------- Public API --------------------------------------------

/// Root application component.
#[component]
pub fn App() -> Element {
    let raw_input = use_signal(String::new); // Raw text the user types/pastes into the editor
    let target_path = use_signal(|| None::<String>); // Target directory chosen via file dialog
    let status_msg = use_signal(|| String::from("Paste a tree structure to begin 🌱")); // Status message shown in the status bar
    let status_is_error = use_signal(|| false); // Whether the status is an error
    // Parse the input on every change
    let parsed_nodes = use_memo(move || {
        let input = raw_input.read();
        if input.trim().is_empty() {
            return Vec::new();
        }
        parse_tree(&input)
    });

    // Count folders and files for status
    let stats = use_memo(move || {
        let nodes = parsed_nodes.read();
        let folders = nodes.iter().filter(|n| n.is_dir).count();
        let files = nodes.iter().filter(|n| !n.is_dir).count();
        (folders, files)
    });

    rsx! {
        link { rel: "stylesheet", href: asset!("/assets/main.css") }
        div { class: "app-container",
            Toolbar {
                target_path: target_path,
                raw_input: raw_input,
                parsed_nodes: parsed_nodes,
                status_msg: status_msg,
                status_is_error: status_is_error,
            }
            if target_path.read().is_some() {
                div { class: "path-display",
                    span { "📂 Output:" }
                    span { class: "path-value",
                        "{target_path.read().as_deref().unwrap_or(\"\")}"
                    }
                }
            }
            div { class: "main-content",
                EditorPanel { raw_input: raw_input }
                PreviewPanel { parsed_nodes: parsed_nodes }
            }
            StatusBar {
                message: status_msg,
                is_error: status_is_error,
                folder_count: stats.read().0,
                file_count: stats.read().1,
            }
        }
    }
}
