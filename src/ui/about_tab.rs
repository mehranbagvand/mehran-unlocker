use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use crate::i18n::{title_font, tr, with_rtl_layout, Lang};
use crate::ui::AppState;

const SURFACE: Color32 = Color32::from_rgb(18, 24, 34);
const SURFACE_ALT: Color32 = Color32::from_rgb(24, 32, 46);
const BORDER: Color32 = Color32::from_rgb(38, 49, 66);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
const ACCENT: Color32 = Color32::from_rgb(62, 232, 181);
const ACCENT_DARK: Color32 = Color32::from_rgb(9, 19, 24);

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
    with_rtl_layout(ui, lang, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // Hero Intro / About Card
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(18.0)
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let header_layout = if rtl {
                        Layout::right_to_left(Align::Center)
                    } else {
                        Layout::left_to_right(Align::Center)
                    };
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), 104.0),
                        header_layout,
                        |ui| {
                            ui.add(
                                egui::Image::from_bytes(
                                    "bytes://app_icon_about.png",
                                    include_bytes!("../../assets/icon.png"),
                                )
                                .fit_to_exact_size(egui::vec2(92.0, 92.0))
                                .corner_radius(22.0),
                            );
                            ui.add_space(16.0);
                            let col_align = if rtl { Align::RIGHT } else { Align::LEFT };
                            ui.with_layout(Layout::top_down(col_align), |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(tr(lang, "app_title"))
                                            .family(title_font())
                                            .size(26.0)
                                            .color(TEXT_PRIMARY),
                                    );
                                    ui.add_space(6.0);
                                    egui::Frame::new()
                                        .fill(Color32::from_rgba_unmultiplied(62, 232, 181, 22))
                                        .stroke(Stroke::new(
                                            1.0,
                                            Color32::from_rgba_unmultiplied(62, 232, 181, 70),
                                        ))
                                        .corner_radius(12.0)
                                        .inner_margin(egui::Margin::symmetric(10, 3))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                                    .size(11.5)
                                                    .strong()
                                                    .color(ACCENT),
                                            );
                                        });
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(tr(lang, "about_desc"))
                                        .size(13.0)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(tr(lang, "author_footer"))
                                        .size(12.5)
                                        .strong()
                                        .color(Color32::from_rgb(110, 231, 183)),
                                );
                            });
                        },
                    );

                    ui.add_space(14.0);
                    let (sep_rect, _) =
                        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(sep_rect, 0.0, Color32::from_rgb(30, 40, 56));
                    ui.add_space(12.0);

                    ui.horizontal_wrapped(|ui| {
                        let donate_btn = egui::Button::new(
                            RichText::new(tr(lang, "btn_donate"))
                                .size(12.5)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(225, 29, 72))
                        .stroke(Stroke::NONE)
                        .corner_radius(10.0)
                        .min_size(egui::vec2(170.0, 36.0));
                        if ui.add(donate_btn).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(
                                "https://donito.me/mehranBagvand",
                            ));
                        }

                        let gh_btn = egui::Button::new(
                            RichText::new("GitHub Repository")
                                .size(12.5)
                                .color(Color32::from_rgb(203, 213, 225)),
                        )
                        .fill(SURFACE_ALT)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(46, 58, 78)))
                        .corner_radius(10.0)
                        .min_size(egui::vec2(160.0, 36.0));
                        if ui.add(gh_btn).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(
                                "https://github.com/mehranbagvand/mehran-unlocker",
                            ));
                        }
                    });
                });

            ui.add_space(14.0);

            // Update Card
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(18.0)
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr(lang, "update_title"))
                            .family(title_font())
                            .size(18.5)
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(10.0);

                    ui.horizontal_wrapped(|ui| {
                        ui.add_enabled_ui(!state.git_busy, |ui| {
                            let check_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn_check_update"))
                                    .size(12.5)
                                    .color(Color32::from_rgb(203, 213, 225)),
                            )
                            .fill(SURFACE_ALT)
                            .stroke(Stroke::new(1.0, Color32::from_rgb(46, 58, 78)))
                            .corner_radius(10.0)
                            .min_size(egui::vec2(140.0, 36.0));
                            if ui.add(check_btn).clicked() {
                                state.check_git_update();
                            }

                            if crate::updater::can_pull_and_rebuild() {
                                let pull_btn = egui::Button::new(
                                    RichText::new(tr(lang, "btn_pull_rebuild"))
                                        .size(12.5)
                                        .strong()
                                        .color(ACCENT_DARK),
                                )
                                .fill(ACCENT)
                                .stroke(Stroke::NONE)
                                .corner_radius(10.0)
                                .min_size(egui::vec2(160.0, 36.0));
                                if ui.add(pull_btn).clicked() {
                                    state.pull_and_rebuild_git();
                                }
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
                            .fill(Color32::from_rgb(12, 16, 24))
                            .stroke(Stroke::new(1.0, BORDER))
                            .corner_radius(10.0)
                            .inner_margin(12.0)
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
                                .size(12.5)
                                .strong()
                                .color(ACCENT_DARK),
                        )
                        .fill(ACCENT)
                        .stroke(Stroke::NONE)
                        .corner_radius(10.0)
                        .min_size(egui::vec2(180.0, 36.0));
                        if ui.add(release_btn).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                    }
                });
        });
    });
}
