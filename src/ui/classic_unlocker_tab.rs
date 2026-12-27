use ag_unlocker::ops::{Cap, Cmd};
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use crate::i18n::{title_font, tr, translate_log, with_rtl_layout, Lang};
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
    let caps = [
        (Cap::ClientPatch, "cap_client_patch", "tip_client_patch"),
        (Cap::Watchdog, "cap_watchdog", "tip_watchdog"),
        (Cap::Dns, "cap_dns", "tip_dns_bypass"),
        (Cap::LocalProxy, "cap_local_proxy", "tip_local_proxy"),
        (Cap::OwnProxy, "cap_own_proxy", "tip_own_proxy"),
        (Cap::GroupProxy, "cap_group_proxy", "tip_group_proxy"),
        (Cap::DnsRotation, "cap_dns_rotation", "tip_dns_rotation"),
    ];
    let active_count = caps
        .iter()
        .filter(|(cap, _, _)| {
            state
                .unlocker_status
                .as_ref()
                .map(|s| s.get(*cap).is_on())
                .unwrap_or(false)
        })
        .count();

    with_rtl_layout(ui, lang, |ui| {
        // Bounded header row so RTL layout never stretches vertically
        let header_layout = if rtl {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 44.0), header_layout, |ui| {
            ui.label(
                RichText::new(tr(lang, "classic_title"))
                    .family(title_font())
                    .size(22.0)
                    .color(TEXT_PRIMARY),
            );
            let badge_layout = if rtl {
                Layout::left_to_right(Align::Center)
            } else {
                Layout::right_to_left(Align::Center)
            };
            ui.with_layout(badge_layout, |ui| {
                let (bg, fg) = if active_count > 0 {
                    (Color32::from_rgba_unmultiplied(62, 232, 181, 24), ACCENT)
                } else {
                    (SURFACE_ALT, TEXT_MUTED)
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(16.0)
                    .inner_margin(egui::Margin::symmetric(12, 4))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("{active_count}/{}", caps.len()))
                                .size(12.0)
                                .strong()
                                .color(fg),
                        );
                    });
            });
        });

        ui.add_space(10.0);

        egui::ScrollArea::vertical()
            .id_salt("classic_main_scroll")
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);

                // Capabilities Card
                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for (cap, key, tip) in caps {
                        let current = state
                            .unlocker_status
                            .as_ref()
                            .map(|s| s.get(cap).is_on())
                            .unwrap_or(false);
                        let mut val = current;
                        if toggle_row(ui, &mut val, tr(lang, key), tr(lang, tip), rtl) {
                            state.worker.send(Cmd::Set(cap, val));
                        }
                    }

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if primary_button(ui, tr(lang, "btn_enable_all")).clicked() {
                            state.worker.send(Cmd::EnableAll);
                        }
                        if secondary_button(ui, tr(lang, "btn_repair")).clicked() {
                            state.worker.send(Cmd::Repair);
                        }
                        if secondary_button(ui, tr(lang, "btn_refresh")).clicked() {
                            state.worker.send(Cmd::RefreshSystem);
                        }
                    });
                });

                // Overrides Card (Proxy & DNS)
                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr(lang, "http_proxy_lbl"))
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut state.own_proxy_input)
                                .hint_text("http://127.0.0.1:10808")
                                .margin(egui::Margin::symmetric(10, 7))
                                .desired_width(ui.available_width() - 108.0),
                        )
                        .on_hover_text(tr(lang, "tip_own_proxy"));
                        if primary_button(ui, tr(lang, "btn_save")).clicked() {
                            state.worker.send(Cmd::SetOwnProxy {
                                text: state.own_proxy_input.clone(),
                                enable: true,
                            });
                        }
                    });

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(tr(lang, "custom_dns_lbl"))
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut state.custom_dns_input)
                                .hint_text("1.1.1.1, 8.8.8.8")
                                .margin(egui::Margin::symmetric(10, 7))
                                .desired_width(ui.available_width() - 108.0),
                        )
                        .on_hover_text(tr(lang, "tip_dns"));
                        if primary_button(ui, tr(lang, "btn_save")).clicked() {
                            state
                                .worker
                                .send(Cmd::SetCustomDns(state.custom_dns_input.clone()));
                        }
                    });
                });

                // Logs Card
                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr(lang, "classic_logs_title"))
                            .family(title_font())
                            .size(16.5)
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(4.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(12, 16, 24))
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(10.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if state.unlocker_logs.is_empty() {
                                ui.label(
                                    RichText::new(tr(lang, "no_logs"))
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                );
                            } else {
                                egui::ScrollArea::vertical()
                                    .id_salt("unlocker_logs_scroll")
                                    .max_height(200.0)
                                    .show(ui, |ui| {
                                        for line in state.unlocker_logs.iter().rev().take(60).rev() {
                                            let translated = translate_log(lang, line);
                                            ui.label(
                                                RichText::new(translated)
                                                    .size(11.5)
                                                    .color(TEXT_MUTED),
                                            );
                                        }
                                    });
                            }
                        });
                });
            });
    });
}

fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(16.0)
        .inner_margin(20.0)
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(12.5).strong().color(ACCENT_DARK))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(10.0)
            .min_size(egui::vec2(96.0, 34.0)),
    )
}

fn secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(12.0)
                .color(Color32::from_rgb(203, 213, 225)),
        )
        .fill(SURFACE_ALT)
        .stroke(Stroke::new(1.0, Color32::from_rgb(46, 58, 78)))
        .corner_radius(10.0)
        .min_size(egui::vec2(88.0, 34.0)),
    )
}

fn toggle_switch(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let desired_size = egui::vec2(42.0, 24.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(response.id, *value);
    let bg = Color32::from_rgb(
        (36.0 + (ACCENT.r() as f32 - 36.0) * how_on) as u8,
        (46.0 + (ACCENT.g() as f32 - 46.0) * how_on) as u8,
        (62.0 + (ACCENT.b() as f32 - 62.0) * how_on) as u8,
    );
    let radius = rect.height() * 0.5;
    ui.painter().rect_filled(rect, radius, bg);
    let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    let knob_col = if *value {
        ACCENT_DARK
    } else {
        Color32::from_rgb(203, 213, 225)
    };
    ui.painter().circle_filled(
        egui::pos2(circle_x, rect.center().y),
        radius - 3.5,
        knob_col,
    );
    response
}

fn toggle_row(
    ui: &mut egui::Ui,
    value: &mut bool,
    label: &str,
    tip: &str,
    rtl: bool,
) -> bool {
    let mut changed = false;
    let border_col = if *value {
        Color32::from_rgba_unmultiplied(62, 232, 181, 65)
    } else {
        Color32::TRANSPARENT
    };
    egui::Frame::new()
        .fill(SURFACE_ALT)
        .stroke(Stroke::new(1.0, border_col))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let row_layout = if rtl {
                Layout::right_to_left(Align::Center)
            } else {
                Layout::left_to_right(Align::Center)
            };
            let mut lbl_resp = None;
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 26.0), row_layout, |ui| {
                lbl_resp = Some(
                    ui.label(
                        RichText::new(label)
                            .size(12.5)
                            .color(Color32::from_rgb(226, 232, 240)),
                    ),
                );
                let switch_layout = if rtl {
                    Layout::left_to_right(Align::Center)
                } else {
                    Layout::right_to_left(Align::Center)
                };
                ui.with_layout(switch_layout, |ui| {
                    if toggle_switch(ui, value).changed() {
                        changed = true;
                    }
                });
            });
            if let Some(r) = lbl_resp {
                r.on_hover_text(tip);
            }
        });
    changed
}
