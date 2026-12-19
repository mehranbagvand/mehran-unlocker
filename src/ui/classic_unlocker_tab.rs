use ag_unlocker::ops::{Cap, Cmd};
use eframe::egui::{self, Color32, RichText, Stroke};

use crate::i18n::{title_font, tr, with_rtl_layout, Lang};
use crate::ui::AppState;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Frame::group(&egui::Style::default())
                .fill(Color32::from_rgb(20, 26, 36))
                .stroke(Stroke::new(1.0, Color32::from_rgb(38, 49, 68)))
                .corner_radius(14.0)
                .inner_margin(20.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr(lang, "classic_title"))
                            .family(title_font())
                            .size(17.0)
                            .color(Color32::from_rgb(226, 232, 240)),
                    );
                    ui.add_space(8.0);

                    let caps = [
                        (Cap::ClientPatch, "cap_client_patch"),
                        (Cap::Watchdog, "cap_watchdog"),
                        (Cap::Dns, "cap_dns"),
                        (Cap::LocalProxy, "cap_local_proxy"),
                        (Cap::OwnProxy, "cap_own_proxy"),
                        (Cap::GroupProxy, "cap_group_proxy"),
                        (Cap::DnsRotation, "cap_dns_rotation"),
                    ];

                    for (cap, key) in caps {
                        let current = state
                            .unlocker_status
                            .as_ref()
                            .map(|s| s.get(cap).is_on())
                            .unwrap_or(false);
                        let mut val = current;
                        if ui.checkbox(&mut val, tr(lang, key)).changed() {
                            state.worker.send(Cmd::Set(cap, val));
                        }
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("HTTP Proxy:");
                        ui.text_edit_singleline(&mut state.own_proxy_input);
                        if ui.button(tr(lang, "btn_save")).clicked() {
                            state.worker.send(Cmd::SetOwnProxy {
                                text: state.own_proxy_input.clone(),
                                enable: true,
                            });
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Custom DNS:");
                        ui.text_edit_singleline(&mut state.custom_dns_input);
                        if ui.button(tr(lang, "btn_save")).clicked() {
                            state
                                .worker
                                .send(Cmd::SetCustomDns(state.custom_dns_input.clone()));
                        }
                    });

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(tr(lang, "btn_enable_all")).clicked() {
                            state.worker.send(Cmd::EnableAll);
                        }
                        if ui.button(tr(lang, "btn_repair")).clicked() {
                            state.worker.send(Cmd::Repair);
                        }
                        if ui.button(tr(lang, "btn_refresh")).clicked() {
                            state.worker.send(Cmd::RefreshSystem);
                        }
                    });
                });

            ui.add_space(10.0);
            egui::Frame::group(&egui::Style::default())
                .fill(Color32::from_rgb(20, 26, 36))
                .stroke(Stroke::new(1.0, Color32::from_rgb(38, 49, 68)))
                .corner_radius(14.0)
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .id_salt("unlocker_logs_scroll")
                        .max_height(180.0)
                        .show(ui, |ui| {
                            for line in state.unlocker_logs.iter().rev().take(50).rev() {
                                ui.label(
                                    RichText::new(line)
                                        .monospace()
                                        .size(11.5)
                                        .color(Color32::from_rgb(148, 163, 184)),
                                );
                            }
                        });
                });
        });
    });
}
