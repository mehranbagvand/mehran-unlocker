use eframe::egui::{self, Color32, RichText};

use crate::i18n::{tr, with_rtl_layout, Lang};
use crate::orchestrator::{ConnectParams, NetworkMode};
use crate::ui::AppState;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(6.0);
            render_status_card(ui, state, lang);
            ui.add_space(10.0);
            render_location_card(ui, state, lang);
            ui.add_space(10.0);
            render_mode_card(ui, state, lang);
            ui.add_space(12.0);
            render_action_button(ui, state, lang);
            ui.add_space(8.0);
        });
    });
}

fn card_frame() -> egui::Frame {
    egui::Frame::group(&egui::Style::default())
        .fill(Color32::from_rgb(24, 28, 36))
        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(48, 56, 72)))
        .corner_radius(10.0)
        .inner_margin(14.0)
}

fn render_status_card(ui: &mut egui::Ui, state: &AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "status_title"))
                .size(16.0)
                .strong()
                .color(Color32::from_rgb(226, 232, 240)),
        );
        ui.add_space(6.0);

        let vpn_up = state
            .vpn_status
            .as_ref()
            .map(|s| s.is_running())
            .unwrap_or(false);
        let vpn_color = if vpn_up {
            Color32::from_rgb(52, 211, 153)
        } else {
            Color32::from_rgb(248, 113, 113)
        };
        let vpn_text = if vpn_up {
            tr(lang, "vpn_connected")
        } else {
            tr(lang, "vpn_disconnected")
        };
        ui.label(RichText::new(vpn_text).color(vpn_color).strong());

        let unlocker_up = state
            .unlocker_status
            .as_ref()
            .map(|s| s.client_patch.is_on())
            .unwrap_or(false);
        let unlocker_color = if unlocker_up {
            Color32::from_rgb(52, 211, 153)
        } else {
            Color32::from_rgb(251, 191, 36)
        };
        let unlocker_text = if unlocker_up {
            tr(lang, "unlocker_active")
        } else {
            tr(lang, "unlocker_inactive")
        };
        ui.label(RichText::new(unlocker_text).color(unlocker_color).strong());

        if let Some(st) = &state.vpn_status {
            let proxy_line = format!("{}: {}", tr(lang, "proxy_port"), st.proxy_addr());
            ui.label(RichText::new(proxy_line).color(Color32::from_rgb(148, 163, 184)));

            if let Some(exit) = &st.exit {
                if !exit.ipv4.is_empty() {
                    let exit_line = format!(
                        "{}: {} ({}, {})",
                        tr(lang, "exit_ip"),
                        exit.ipv4,
                        exit.country_name,
                        exit.city
                    );
                    ui.label(RichText::new(exit_line).color(Color32::from_rgb(148, 163, 184)));
                }
            }
        }
    });
}

fn render_location_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "location_title"))
                    .size(16.0)
                    .strong()
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            if ui.button(tr(lang, "ping_servers")).clicked() {
                state.trigger_ping_locations();
            }
        });
        ui.add_space(6.0);

        ui.checkbox(&mut state.auto_location, tr(lang, "auto_location"));

        if !state.auto_location {
            ui.add_space(4.0);
            let current_label = state
                .locations
                .iter()
                .find(|l| l.code == state.selected_location)
                .map(|l| format!("{} - {} ({})", l.code, l.name, l.city))
                .unwrap_or_else(|| state.selected_location.clone());

            egui::ComboBox::from_id_salt("location_combo")
                .selected_text(current_label)
                .width(ui.available_width().min(420.0))
                .show_ui(ui, |ui| {
                    for loc in &state.locations {
                        let ping_str = loc
                            .latency()
                            .map(|ms| format!(" [{ms} ms]"))
                            .unwrap_or_default();
                        let label = format!("{} - {} ({}){}", loc.code, loc.name, loc.city, ping_str);
                        ui.selectable_value(
                            &mut state.selected_location,
                            loc.code.clone(),
                            label,
                        );
                    }
                });
        }
    });
}

fn render_mode_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "mode_title"))
                .size(16.0)
                .strong()
                .color(Color32::from_rgb(226, 232, 240)),
        );
        ui.add_space(6.0);

        ui.radio_value(
            &mut state.network_mode,
            NetworkMode::SystemProxy,
            tr(lang, "mode_sys_proxy"),
        );
        ui.radio_value(
            &mut state.network_mode,
            NetworkMode::Tun,
            tr(lang, "mode_tun"),
        );
        ui.radio_value(
            &mut state.network_mode,
            NetworkMode::LocalProxyOnly,
            tr(lang, "mode_local"),
        );

        ui.add_space(6.0);
        ui.checkbox(&mut state.enable_sign_in_unlock, tr(lang, "opt_signin_unlock"));
        ui.checkbox(&mut state.enable_unlocker_proxy, tr(lang, "opt_bind_proxy"));
    });
}

fn render_action_button(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let vpn_up = state
        .vpn_status
        .as_ref()
        .map(|s| s.is_running())
        .unwrap_or(false);
    let busy = state.orchestrator_rx.is_some();

    if let Some(step) = &state.orchestrator_progress {
        ui.label(
            RichText::new(tr(lang, Box::leak(step.clone().into_boxed_str())))
                .color(Color32::from_rgb(96, 165, 250)),
        );
    }
    if let Some(err) = &state.last_error {
        ui.label(RichText::new(err).color(Color32::from_rgb(248, 113, 113)));
    }

    ui.add_space(4.0);
    ui.add_enabled_ui(!busy, |ui| {
        if !vpn_up {
            let btn = egui::Button::new(
                RichText::new(tr(lang, "btn_connect_unlock"))
                    .size(17.0)
                    .strong()
                    .color(Color32::WHITE),
            )
            .fill(Color32::from_rgb(16, 185, 129))
            .min_size(egui::vec2(240.0, 44.0));
            if ui.add(btn).clicked() {
                let params = ConnectParams {
                    auto_location: state.auto_location,
                    location_code: state.selected_location.clone(),
                    mode: state.network_mode,
                    enable_unlocker_proxy: state.enable_unlocker_proxy,
                    enable_sign_in_unlock: state.enable_sign_in_unlock,
                };
                state.start_connect_and_unlock(params);
            }
        } else {
            let btn = egui::Button::new(
                RichText::new(tr(lang, "btn_disconnect"))
                    .size(17.0)
                    .strong()
                    .color(Color32::WHITE),
            )
            .fill(Color32::from_rgb(239, 68, 68))
            .min_size(egui::vec2(240.0, 44.0));
            if ui.add(btn).clicked() {
                state.start_disconnect(false);
            }
        }
    });
}
