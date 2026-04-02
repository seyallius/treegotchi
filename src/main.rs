//! main.rs - Entry point for treegotchi desktop application.
//! Configures the Dioxus desktop window and launches the app.

mod app;
mod components;
mod core;

use dioxus::prelude::*;

fn main() {
    let cfg = dioxus::desktop::Config::new().with_window(
        dioxus::desktop::WindowBuilder::new()
            .with_title("treegotchi 🌱")
            .with_inner_size(dioxus::desktop::LogicalSize::new(1000.0, 650.0))
            .with_resizable(true),
    );

    LaunchBuilder::desktop().with_cfg(cfg).launch(app::App);
}
