use eframe::egui::{self, Color32, RichText, Stroke};

use crate::i18n::{title_font, tr, with_rtl_layout, Lang};
use crate::ui::AppState;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.columns(2, |cols| {
                cols[0].spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
                render_network_settings_card(&mut cols[0], state, lang);
                cols[0].add_space(14.0);
                render_routing_card(&mut cols[0], state, lang);

                cols[1].spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
                render_warp_card(&mut cols[1], state, lang);
                cols[1].add_space(14.0);
                render_accounts_card(&mut cols[1], state, lang);
            });
            ui.add_space(14.0);
            render_tun_programs_card(ui, state, lang);
            ui.add_space(14.0);
            render_logs_card(ui, state, lang);
        });
    });
}

fn card_frame() -> egui::Frame {
    egui::Frame::group(&egui::Style::default())
        .fill(Color32::from_rgb(20, 26, 36))
        .stroke(Stroke::new(1.0, Color32::from_rgb(38, 49, 68)))
        .corner_radius(14.0)
        .inner_margin(20.0)
}

fn render_network_settings_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "vpn_net_title"))
                    .family(title_font())
                    .size(17.0)
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            if ui.button(tr(lang, "btn_refresh")).clicked() {
                state.refresh_vpn_all();
            }
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(tr(lang, "listen_addr"));
            ui.text_edit_singleline(&mut state.vpn_cfg_edit.proxy_listen);
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "transport_label"));
            egui::ComboBox::from_id_salt("transport_combo")
                .selected_text(&state.vpn_cfg_edit.transport)
                .show_ui(ui, |ui| {
                    for t in ["h2", "h3", "auto"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.transport, t.to_string(), t);
                    }
                });
            ui.label(tr(lang, "ip_ver_label"));
            egui::ComboBox::from_id_salt("ipver_combo")
                .selected_text(&state.vpn_cfg_edit.ip_version)
                .show_ui(ui, |ui| {
                    for v in ["auto", "ipv4", "ipv6"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.ip_version, v.to_string(), v);
                    }
                });
        });

        ui.checkbox(&mut state.vpn_cfg_edit.api_relay_enabled, tr(lang, "api_relay_lbl"));
        ui.checkbox(&mut state.vpn_cfg_edit.shared_relay_enabled, tr(lang, "shared_relay_lbl"));
        ui.checkbox(&mut state.vpn_cfg_edit.warp_enabled, tr(lang, "warp_enabled_lbl"));
        ui.checkbox(&mut state.vpn_cfg_edit.routing_enabled, tr(lang, "routing_enabled_lbl"));

        ui.horizontal(|ui| {
            ui.label("ECH:");
            egui::ComboBox::from_id_salt("ech_combo")
                .selected_text(&state.vpn_cfg_edit.api_relay_ech)
                .show_ui(ui, |ui| {
                    for v in ["on", "auto", "off"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.api_relay_ech, v.to_string(), v);
                    }
                });
            ui.label("Hello Split:");
            egui::ComboBox::from_id_salt("hello_combo")
                .selected_text(&state.vpn_cfg_edit.hello_split)
                .show_ui(ui, |ui| {
                    for v in ["auto", "on", "off"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.hello_split, v.to_string(), v);
                    }
                });
        });

        ui.checkbox(&mut state.vpn_cfg_edit.upstream_proxy_enabled, tr(lang, "upstream_proxy_lbl"));
        if state.vpn_cfg_edit.upstream_proxy_enabled {
            ui.horizontal(|ui| {
                ui.label("URL:");
                ui.text_edit_singleline(&mut state.vpn_cfg_edit.upstream_proxy);
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(tr(lang, "btn_save")).clicked() {
                state.save_vpn_settings();
            }
            if ui.button(tr(lang, "btn_reset")).clicked() {
                state.reset_vpn_settings();
            }
        });
    });
}

fn render_warp_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "warp_title"))
                .family(title_font())
                .size(17.0)
                .color(Color32::from_rgb(226, 232, 240)),
        );
        ui.add_space(6.0);
        if let Some(w) = &state.warp_info {
            ui.label(format!(
                "Available: {} | Active: {} | Colo: {} ({}) | Latency: {}",
                w.available, w.active, w.colo, w.colo_city, w.latency
            ));
            if !w.exit.is_empty() {
                ui.label(format!("Exit: {}", w.exit));
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(tr(lang, "btn_test_warp")).clicked() {
                state.test_warp();
            }
            if ui.button(tr(lang, "btn_clear_warp")).clicked() {
                state.clear_warp();
            }
        });
    });
}

fn render_routing_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "routing_title"))
                .family(title_font())
                .size(17.0)
                .color(Color32::from_rgb(226, 232, 240)),
        );
        ui.add_space(6.0);
        if let Some(r) = &state.routing_info {
            ui.label(format!(
                "Enabled: {} | Region: {} | Source: {}",
                r.enabled, r.region, r.source
            ));
            ui.label(format!("Direct: {}", r.direct.join(", ")));
        }
        ui.add_space(6.0);
        if ui.button(tr(lang, "btn_update_routing")).clicked() {
            state.update_routing();
        }
    });
}

fn render_accounts_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "accounts_title"))
                .family(title_font())
                .size(17.0)
                .color(Color32::from_rgb(226, 232, 240)),
        );
        ui.add_space(6.0);
        if let Some(acc) = &state.accounts_info {
            let items = acc.accounts.clone();
            for a in items {
                egui::Frame::new()
                    .fill(Color32::from_rgb(24, 32, 46))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let badge = if a.active { "● " } else { "○ " };
                            let col = if a.active {
                                Color32::from_rgb(52, 211, 153)
                            } else {
                                Color32::from_rgb(148, 163, 184)
                            };
                            ui.label(RichText::new(format!("{badge}{}", a.email)).color(col).strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button(tr(lang, "btn_delete")).clicked() {
                                    state.delete_account(&a.id);
                                }
                                if ui.small_button(tr(lang, "btn_refresh")).clicked() {
                                    state.refresh_account(&a.id);
                                }
                                if !a.active && ui.small_button(tr(lang, "btn_activate")).clicked() {
                                    state.activate_account(&a.id);
                                }
                            });
                        });
                    });
                ui.add_space(4.0);
            }
        } else {
            ui.label("-");
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            RichText::new(tr(lang, "signin_title"))
                .size(13.5)
                .strong()
                .color(Color32::from_rgb(56, 189, 248)),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(tr(lang, "email_lbl"));
            ui.text_edit_singleline(&mut state.signin_email);
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "password_lbl"));
            ui.add(egui::TextEdit::singleline(&mut state.signin_password).password(true));
        });

        if state.signin_session_id.is_some() {
            ui.horizontal(|ui| {
                ui.label(tr(lang, "code_lbl"));
                ui.text_edit_singleline(&mut state.signin_code);
                if ui.button(tr(lang, "btn_submit_code")).clicked() {
                    state.submit_signin_code();
                }
            });
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(!state.signin_busy, |ui| {
                if ui.button(tr(lang, "btn_signin_email")).clicked() {
                    state.start_signin_email();
                }
                if ui.button(tr(lang, "btn_signin_browser")).clicked() {
                    state.start_signin_browser();
                }
            });
            if state.signin_busy {
                ui.spinner();
            }
        });
        if let Some(msg) = &state.signin_message {
            ui.add_space(4.0);
            ui.label(RichText::new(msg).size(12.0).color(Color32::from_rgb(253, 224, 71)));
        }
    });
}

fn render_tun_programs_card(ui: &mut egui::Ui, state: &AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "tun_title"))
                .family(title_font())
                .size(17.0)
                .color(Color32::from_rgb(226, 232, 240)),
        );
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("tun_programs_scroll")
            .max_height(110.0)
            .show(ui, |ui| {
                for p in state.tun_programs.iter().take(20) {
                    ui.label(
                        RichText::new(format!("{} — {}", p.name, p.path))
                            .size(12.0)
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                }
            });
    });
}

fn render_logs_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "logs_title"))
                    .family(title_font())
                    .size(17.0)
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            if ui.button(tr(lang, "btn_test_dns")).clicked() {
                state.test_dns();
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("vpn_logs_scroll")
            .max_height(150.0)
            .show(ui, |ui| {
                for line in state.vpn_logs.iter().rev().take(40).rev() {
                    ui.label(
                        RichText::new(line)
                            .monospace()
                            .size(11.5)
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                }
            });
    });
}
