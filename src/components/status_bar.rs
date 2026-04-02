//! status_bar.rs - Bottom status bar showing messages and parsed stats.

use dioxus::prelude::*;

// -------------------------------------------- Public API --------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct StatusBarProps {
    pub message: Signal<String>,
    pub is_error: Signal<bool>,
    pub folder_count: usize,
    pub file_count: usize,
}

/// Bottom status bar with message and file/folder counts.
#[component]
pub fn StatusBar(props: StatusBarProps) -> Element {
    let message = props.message.read();
    let is_error = *props.is_error.read();

    let msg_class = if is_error {
        "status-error"
    } else {
        "status-success"
    };

    rsx! {
        div { class: "status-bar",
            span { class: "{msg_class}", "{message}" }
            span { class: "status-info",
                "📁 {props.folder_count}  📄 {props.file_count}"
            }
        }
    }
}
