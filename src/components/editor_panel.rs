//! editor_panel.rs - Text editor panel where the user pastes their tree structure.

use dioxus::prelude::*;

// -------------------------------------------- Public API --------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct EditorPanelProps {
    pub raw_input: Signal<String>,
}

/// Left panel with a textarea for tree input.
#[component]
pub fn EditorPanel(props: EditorPanelProps) -> Element {
    let mut raw_input = props.raw_input;

    rsx! {
        div { class: "editor-panel",
            div { class: "panel-header", "📝 Tree Input" }
            textarea {
                class: "editor-textarea",
                placeholder: PLACEHOLDER_TEXT,
                value: "{raw_input}",
                spellcheck: false,
                oninput: move |evt| {
                    raw_input.set(evt.value().clone());
                },
            }
        }
    }
}

// -------------------------------------------- Internal --------------------------------------------

const PLACEHOLDER_TEXT: &str = r#"Paste your tree structure here, e.g.:

treegotchi/
├── Cargo.lock
├── Cargo.toml
├── justfile
├── README.md
├── src
│    ├── app.rs
│    ├── components
│    │   ├── editor_panel.rs
│    │   ├── mod.rs
│    │   ├── preview_panel.rs
│    │   ├── status_bar.rs
│    │   └── toolbar.rs
│    ├── core
│    │   ├── builder.rs
│    │   ├── mod.rs
│    │   ├── parser.rs
│    │   └── tree_node.rs
│    └── main.rs
│
└── something.txt

Or use simple indented format:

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
something.txt"#;
