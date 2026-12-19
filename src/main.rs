mod flags;
mod i18n;
mod orchestrator;
mod ui;
mod vpn_client;
mod vpn_process;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 680.0])
            .with_min_inner_size([760.0, 520.0])
            .with_title("Mehran Unlocker — مهران آنلاکر"),
        ..Default::default()
    };
    eframe::run_native(
        "Mehran Unlocker",
        options,
        Box::new(|cc| Ok(Box::new(ui::AppState::new(cc)))),
    )
}
