set shell := ["bash", "-c"]

# ------------------------------------------------------------------------------
# Default
# ------------------------------------------------------------------------------

# Default target: list available commands
default:
    @just --list

# ------------------------------------------------------------------------------
# Development
# ------------------------------------------------------------------------------

# Set nightly Rust version.
[group('Development')]
nightly:
    rustup override set nightly

# Unset nightly Rust version.
[group('Development')]
nightly-unset:
    rustup override unset

# Run treeclip with default flags. Optional: pass a directory.
[group('Development')]
[linux]
treeclip dir="":
    treeclip run {{dir}} -f -t -v -c --stats

# Run development server for desktop.
[group('Development')]
dev:
    dx serve --platform desktop

# Build a release version.
[group('Development')]
release:
    cargo build --release

# Bundle the application with dx.
[group('Development')]
bundle:
    dx bundle --platform desktop --release

# Run Clippy with all targets and features.
[group('Development')]
clippy:
    cargo clippy --all-targets --all-features

# ------------------------------------------------------------------------------
# Docs
# ------------------------------------------------------------------------------

# Generate docs.rs documentation.
[group('Docs')]
docs-rs open="":
    cargo doc {{open}}

# Generate README.md from inline docs.
[group('Docs')]
docs-readme file="README.md":
    cargo readme > {{file}}

# ------------------------------------------------------------------------------
# Git
# ------------------------------------------------------------------------------

# Commit staged changes with amend.
[group('Git')]
amend:
    git commit -a --amend

# Interactive rebase for the last n commits (Usage: just rebase 5)
[group('Git')]
rebase n="3":
    git rebase -i HEAD~{{n}}
