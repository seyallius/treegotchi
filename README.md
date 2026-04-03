# 🌱 treegotchi

**Feed it a tree structure, watch it grow.**

A lightweight Dioxus desktop app that instantly converts textual folder trees into real directory structures on disk.

---

## ✨ Features

- 🎯 **Dual Format Support** — Parses both `tree` command output and simple indentation
- 👀 **Live Preview** — See your structure before building
- 📂 **Native File Picker** — Choose output directory with system dialog
- ⚡ **Instant Creation** — Generates folders and files in milliseconds
- 🪶 **Minimal Dependencies** — Only Dioxus + rfd, no bloat

---

## 🚀 Quick Start

### Prerequisites

- Rust 1.92+ with cargo
- Dioxus CLI (optional): `cargo install dioxus-cli`

### Run

```bash
# With Dioxus CLI
dx serve --platform desktop

# Or with cargo
cargo run --release
```

---

## 📝 Usage

1. **Paste** your tree structure into the left editor
2. **Pick** an output folder using the 📂 button
3. **Build** and watch your structure materialize! 🌳

### Supported Formats

**Tree CLI Style:**
project/
├── src/
│ ├── main.rs
│ └── lib.rs
└── Cargo.toml

**Simple Indentation:**
project/
src/
main.rs
lib.rs
Cargo.toml

Both formats work seamlessly — even mixed together.

---

## 🏗️ Architecture

src/
├── main.rs # Window setup
├── app.rs # Root state + layout
├── components/ # UI layer
│ ├── editor_panel.rs
│ ├── preview_panel.rs
│ ├── toolbar.rs
│ └── status_bar.rs
└── core/ # Domain logic
├── parser.rs # Text → TreeNode
├── builder.rs # TreeNode → Filesystem
└── tree_node.rs # Data structures

Clean separation: **UI → Core → Filesystem**

---

## 🎯 Why treegotchi?

Developers constantly share project structures in:

- GitHub issues & PRs
- Documentation
- Architecture diagrams
- Blog posts & tutorials

**treegotchi** turns those text structures into **real directories instantly** — no manual clicking through folder
dialogs.

---

## 🛠️ Building

```bash
# Development
cargo run

# Optimized release
cargo build --release

# Bundle for distribution (requires dx CLI)
dx bundle --release
```

---

## 📦 Dependencies

Kept intentionally minimal:

- `dioxus` — Reactive UI framework
- `rfd` — Native file dialogs

Everything else is pure Rust std library.

---

## 📄 License

MIT — See [LICENSE](./LICENSE) for details.

---

## 🤝 Contributing

Issues and PRs welcome! This is a small focused tool — let's keep it that way.

---

**Made with 💜 by developers, for developers**
