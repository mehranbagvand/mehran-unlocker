#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod browser_signin;
mod flags;
mod i18n;
mod orchestrator;
mod tray;
mod ui;
mod updater;
mod vpn_client;
mod vpn_process;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result {
    ag_unlocker::dispatch_helper_cli_and_single_instance();

    let icon = Arc::new(egui::IconData {
        rgba: include_bytes!("../assets/icon_128.rgba").to_vec(),
        width: 128,
        height: 128,
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 680.0])
            .with_min_inner_size([760.0, 520.0])
            .with_minimize_button(true)
            .with_icon(icon)
            .with_title("Mehran Unlocker — مهران آنلاکر"),
        ..Default::default()
    };
    eframe::run_native(
        "Mehran Unlocker",
        options,
        Box::new(|cc| Ok(Box::new(ui::AppState::new(cc)))),
    )
}
