# 🌱 treegotchi

Feed it a tree structure, watch it grow.

`treegotchi` is a small **Dioxus desktop app** that converts a textual folder tree into a real directory structure on
disk.

Paste something like this:

```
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
```

Or:

```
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
something.txt
```

Choose an output folder.

Press **Build**.

Boom — the entire structure appears.

---

# Features

• Parses `tree` command output  
• Supports simple indentation format  
• Live preview before building  
• Native folder picker  
• Extremely small dependency footprint

---

# Supported Input Formats

### Tree CLI style

```
project/
├── src/
│   └── main.rs
└── Cargo.toml
```

### Simple indentation

```
project/
src/
main.rs
Cargo.toml
```

Both formats can be mixed.

---

# Running

If you use **Dioxus CLI**

`dx serve --platform desktop`

Or with the provided Justfile

`just dev`

---

# Example

Input:

```
backend/
cmd/
server/
main.go
internal/
service/
user.go
go.mod
```

Output:

```
backend
├── cmd
│   └── server
│       └── main.go
├── internal
│   └── service
│       └── user.go
└── go.mod
```

---

# Architecture

```
src/
main.rs        → window setup
app.rs         → root state + layout

components/    → UI
editor_panel
preview_panel
toolbar
status_bar

core/          → domain logic
parser       → tree text → nodes
builder      → nodes → filesystem
tree_node    → data structures
```

Clear separation:

```
UI (Dioxus)
    ↓
Core Domain Logic
    ↓
Filesystem
```

---

# Dependencies

Minimal by design; `dioxus`, `rfd`. Everything else is **Rust std**.

---

# Why this exists

Developers often paste project structures like this in:

• GitHub issues  
• documentation  
• architecture docs  
• blog posts

`treegotchi` turns those structures into **real directories instantly**.

---

# License

[MIT](./LICENSE)
