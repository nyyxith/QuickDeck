// QuickDeck – main entry point.
// Initialises logging, loads config/db, then hands off to eframe.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod applications;
mod commands;
mod config;
mod database;
mod hotkeys;
mod tray;
mod ui;
mod windows;
mod workflows;

use anyhow::Result;

fn main() -> Result<()> {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Info)
        .init();

    // Initialise COM for the Windows Shell APIs used by app-discovery.
    #[cfg(target_os = "windows")]
    windows::init_com();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("QuickDeck")
            .with_inner_size([720.0, 500.0])
            .with_min_inner_size([480.0, 300.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true)
            .with_always_on_top()
            .with_taskbar(false),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "QuickDeck",
        options,
        Box::new(|cc| Ok(Box::new(app::QuickDeckApp::new(cc)))),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {}", e))
}
