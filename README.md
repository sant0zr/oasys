# Oasys

<p align="center">
  <strong>A modern, standalone code editor for the terminal.</strong>
</p>

<p align="center">
  Built with Rust. Designed for developers.
</p>

---

## Overview

**Oasys** is a modern, standalone terminal-based code editor (TUI) built entirely with Rust.

Designed to provide a focused, efficient and customizable coding experience directly inside the terminal, Oasys aims to combine the simplicity of traditional terminal editors with the capabilities and usability of modern code editors.

Its architecture is modular, with an independent editing engine designed to support future features such as syntax highlighting, language server integration, intelligent code completion and extensibility.

## Vision

The goal of Oasys is to create a terminal-native development environment that is:

- **Fast:** optimized for responsiveness and efficient text manipulation.
- **Modern:** a clean and intuitive terminal interface.
- **Standalone:** an independent editor, not dependent on another development environment.
- **Extensible:** modular architecture designed for future integrations.
- **Reliable:** predictable editing behavior and robust file handling.

## Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Core programming language |
| Ratatui | Terminal user interface |
| Crossterm | Terminal interaction and input events |
| Ropey | Efficient text buffer |
| Tree-sitter | Code parsing and syntax highlighting |
| Tokio | Asynchronous runtime |
| Serde | Configuration serialization |

## Architecture

Oasys follows a modular architecture that separates the editing engine from the user interface and external integrations.

```text
oasys/
├── Cargo.toml
├── Cargo.lock
│
├── crates/
│   └── oasys-core/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── buffer.rs
│           └── cursor.rs
│
└── src/
    └── main.rs
```

### Core Components

**oasys-core**

The foundation of the editor. Responsible for text manipulation, cursor management, selection, editing history and buffer operations.

**oasys-ui**

Responsible for terminal rendering, layouts, components, user interaction and visual presentation.

**oasys-syntax**

Handles code parsing, language support and syntax highlighting.

**oasys-lsp**

Provides communication with Language Server Protocol implementations.

**oasys-terminal**

Manages terminal-specific functionality and external command execution.

## Development Roadmap

Oasys is currently in its early development stage.

### Phase 1 — Core Editor

- [x] Initial Rust project
- [x] Cargo workspace setup
- [x] Core crate initialization
- [x] Basic text buffer
- [x] Cursor management
- [x] Character insertion and deletion
- [x] Basic cursor navigation
- [ ] Text selection
- [ ] Undo and redo
- [ ] Editing transactions
- [ ] Improved Unicode handling
- [ ] Buffer optimization

### Phase 2 — File Management

- [ ] File opening
- [ ] File saving
- [ ] File modification tracking
- [ ] Directory navigation
- [ ] File encoding support
- [ ] Line ending detection

### Phase 3 — Terminal Interface

- [ ] Ratatui integration
- [ ] Editor viewport
- [ ] Status bar
- [ ] File explorer
- [ ] File tabs
- [ ] Command palette
- [ ] Customizable themes

### Phase 4 — Syntax Engine

- [ ] Tree-sitter integration
- [ ] Syntax highlighting
- [ ] Language detection
- [ ] Multiple language support
- [ ] Code navigation

### Phase 5 — Developer Experience

- [ ] LSP integration
- [ ] Code completion
- [ ] Diagnostics
- [ ] Code actions
- [ ] Search and replace
- [ ] Git integration
- [ ] Integrated terminal

### Phase 6 — Extensibility

- [ ] Plugin architecture
- [ ] User configuration
- [ ] Custom keybindings
- [ ] Extension management
- [ ] Advanced customization

## Getting Started

### Requirements

- Rust toolchain (stable)
- Cargo
- Git
- A compatible terminal emulator

### Installation

Clone the repository:

```bash
git clone <repository-url>
cd oasys
```

Build the project:

```bash
cargo build
```

Run the project:

```bash
cargo run
```

### Development

Check the workspace:

```bash
cargo check
```

Run tests:

```bash
cargo test
```

Format the source code:

```bash
cargo fmt
```

Run Clippy:

```bash
cargo clippy --all-targets --all-features
```

## Project Principles

Oasys is being developed around a few fundamental principles:

1. **Core independence:** the editing engine must not depend on the TUI.
2. **Modularity:** each subsystem should have a clearly defined responsibility.
3. **Performance:** data structures and algorithms should be selected with editing efficiency in mind.
4. **Consistency:** editing operations should behave predictably.
5. **Maintainability:** the codebase should remain easy to understand and extend.

## Project Status

**Early Development — Pre-alpha**

Oasys is actively being developed. Its core architecture and editing engine are still evolving.

Features listed in the roadmap represent development goals and are not necessarily available yet.

## License

License not yet defined.

---

<p align="center">
  <strong>Oasys</strong>
  <br />
  A focused environment for developers.
</p>
