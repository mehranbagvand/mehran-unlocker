use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use crate::i18n::{title_font, tr, with_rtl_layout, Lang};
use crate::ui::AppState;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
    with_rtl_layout(ui, lang, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // About Card
            egui::Frame::group(&egui::Style::default())
                .fill(Color32::from_rgb(18, 24, 34))
                .stroke(Stroke::NONE)
                .corner_radius(16.0)
                .inner_margin(20.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_top(|ui| {
                        let draw_logo = |ui: &mut egui::Ui| {
                            ui.add(
                                egui::Image::from_bytes(
                                    "bytes://app_icon_about.png",
                                    include_bytes!("../../assets/icon.png"),
                                )
                                .fit_to_exact_size(egui::vec2(96.0, 96.0))
                                .corner_radius(20.0),
                            );
                        };

                        if !rtl {
                            draw_logo(ui);
                            ui.add_space(16.0);
                        }

                        let col_align = if rtl { Align::RIGHT } else { Align::LEFT };
                        let info_w =
                            (ui.available_width() - if rtl { 116.0 } else { 0.0 }).max(240.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(info_w, 0.0),
                            Layout::top_down(col_align),
                            |ui| {
                                ui.label(
                                    RichText::new(tr(lang, "about_title"))
                                        .family(title_font())
                                        .size(22.0)
                                        .color(Color32::from_rgb(56, 189, 248)),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "{}  v{}",
                                        tr(lang, "app_title"),
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .size(14.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(tr(lang, "about_desc"))
                                        .size(13.0)
                                        .color(Color32::from_rgb(148, 163, 184)),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(tr(lang, "author_footer"))
                                        .size(13.0)
                                        .strong()
                                        .color(Color32::from_rgb(110, 231, 183)),
                                );
                                ui.add_space(6.0);
                                ui.hyperlink_to(
                                    "https://github.com/mehranbagvand/mehran-unlocker",
                                    "https://github.com/mehranbagvand/mehran-unlocker",
                                );
                                ui.add_space(10.0);
                                let donate_btn = egui::Button::new(
                                    RichText::new(tr(lang, "btn_donate"))
                                        .size(13.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(225, 29, 72))
                                .stroke(Stroke::NONE)
                                .corner_radius(10.0)
                                .min_size(egui::vec2(190.0, 34.0));
                                if ui.add(donate_btn).clicked() {
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                                        "https://donito.me/mehranBagvand",
                                    ));
                                }
                            },
                        );

                        if rtl {
                            ui.add_space(16.0);
                            draw_logo(ui);
                        }
                    });
                });

            ui.add_space(14.0);

            // Git Update Card
            egui::Frame::group(&egui::Style::default())
                .fill(Color32::from_rgb(18, 24, 34))
                .stroke(Stroke::NONE)
                .corner_radius(16.0)
                .inner_margin(20.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr(lang, "update_title"))
                            .family(title_font())
                            .size(18.0)
                            .color(Color32::from_rgb(241, 245, 249)),
                    );
                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(!state.git_busy, |ui| {
                            let check_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn_check_update"))
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(14, 116, 144))
                            .corner_radius(8.0)
                            .min_size(egui::vec2(140.0, 34.0));
                            if ui.add(check_btn).clicked() {
                                state.check_git_update();
                            }

                            let pull_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn_pull_rebuild"))
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(16, 185, 129))
                            .corner_radius(8.0)
                            .min_size(egui::vec2(170.0, 34.0));
                            if ui.add(pull_btn).clicked() {
                                state.pull_and_rebuild_git();
                            }
                        });

                        if state.git_busy {
                            ui.spinner();
                            ui.label(
                                RichText::new(tr(lang, "updating_git"))
                                    .color(Color32::from_rgb(96, 165, 250)),
                            );
                        }
                    });

                    if let Some(msg) = &state.git_status_msg {
                        ui.add_space(10.0);
                        egui::Frame::new()
                            .fill(Color32::from_rgb(23, 31, 45))
                            .corner_radius(8.0)
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(msg)
                                        .monospace()
                                        .size(12.0)
                                        .color(Color32::from_rgb(203, 213, 225)),
                                );
                            });
                    }

                    if let Some(url) = &state.latest_release_url {
                        ui.add_space(10.0);
                        let release_btn = egui::Button::new(
                            RichText::new(tr(lang, "btn_open_release"))
                                .size(13.0)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(37, 99, 235))
                        .corner_radius(8.0)
                        .min_size(egui::vec2(190.0, 34.0));
                        if ui.add(release_btn).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                    }
                });
        });
    });
}
