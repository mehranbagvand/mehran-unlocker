use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use crate::i18n::{title_font, tr, translate_log, with_rtl_layout, Lang};
use crate::ui::{AppState, SettingsSubTab};

const SURFACE: Color32 = Color32::from_rgb(18, 24, 34);
const SURFACE_ALT: Color32 = Color32::from_rgb(24, 32, 46);
const BORDER: Color32 = Color32::from_rgb(38, 49, 66);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
const ACCENT: Color32 = Color32::from_rgb(62, 232, 181);
const ACCENT_DARK: Color32 = Color32::from_rgb(9, 19, 24);
const DANGER_BG: Color32 = Color32::from_rgb(44, 22, 28);
const DANGER_BORDER: Color32 = Color32::from_rgb(120, 48, 58);
const DANGER_TEXT: Color32 = Color32::from_rgb(252, 165, 165);
const INFO_TEXT: Color32 = Color32::from_rgb(103, 232, 249);

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
    with_rtl_layout(ui, lang, |ui| {
        render_header(ui, state, lang, rtl);
        ui.add_space(12.0);
        render_subtab_bar(ui, state, lang, rtl);
        ui.add_space(14.0);

        if let Some(err) = state.last_error.clone() {
            render_banner(
                ui,
                &err,
                Color32::from_rgb(56, 20, 26),
                Color32::from_rgb(248, 113, 113),
                Color32::from_rgb(254, 202, 202),
            );
            ui.add_space(10.0);
        }
        if let Some(msg) = state.diagnostic_msg.clone() {
            render_banner(
                ui,
                &msg,
                Color32::from_rgba_unmultiplied(62, 232, 181, 22),
                Color32::from_rgba_unmultiplied(62, 232, 181, 90),
                Color32::from_rgb(110, 231, 183),
            );
            ui.add_space(10.0);
        }

        egui::ScrollArea::vertical()
            .id_salt("settings_main_scroll")
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(12.0, 14.0);
                match state.settings_subtab {
                    SettingsSubTab::Accounts => render_accounts_tab(ui, state, lang, rtl),
                    SettingsSubTab::Network => render_network_tab(ui, state, lang, rtl),
                    SettingsSubTab::Routing => render_routing_tab(ui, state, lang, rtl),
                    SettingsSubTab::System => render_system_tab(ui, state, lang, rtl),
                }
                ui.add_space(12.0);
            });
    });
}

fn render_header(ui: &mut egui::Ui, state: &mut AppState, lang: Lang, rtl: bool) {
    let layout = if rtl {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 54.0), layout, |ui| {
        let title_align = if rtl { Align::RIGHT } else { Align::LEFT };
        ui.with_layout(Layout::top_down(title_align), |ui| {
            ui.set_max_width(ui.available_width() - 210.0);
            ui.label(
                RichText::new(tr(lang, "settings_page_title"))
                    .family(title_font())
                    .size(23.0)
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                RichText::new(tr(lang, "settings_page_subtitle"))
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
        });
        let actions_layout = if rtl {
            Layout::left_to_right(Align::Center)
        } else {
            Layout::right_to_left(Align::Center)
        };
        ui.with_layout(actions_layout, |ui| {
            if secondary_button(ui, tr(lang, "btn_refresh")).clicked() {
                state.refresh_vpn_all();
            }
            if secondary_button(ui, tr(lang, "btn_restart_proxy")).clicked() {
                state.restart_proxy();
            }
        });
    });
}

fn render_subtab_bar(ui: &mut egui::Ui, state: &mut AppState, lang: Lang, rtl: bool) {
    let has_account = state.has_account();
    let tabs = [
        (SettingsSubTab::Network, "stab_network", false),
        (SettingsSubTab::Routing, "stab_routing", false),
        (SettingsSubTab::Accounts, "stab_accounts", !has_account),
        (SettingsSubTab::System, "stab_system", false),
    ];

    egui::Frame::new()
        .fill(Color32::from_rgb(13, 18, 26))
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(14.0)
        .inner_margin(egui::Margin::symmetric(6, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let gap = 6.0;
            let btn_w = ((ui.available_width() - gap * (tabs.len() as f32 - 1.0))
                / tabs.len() as f32)
                .max(80.0);
            let layout = if rtl {
                Layout::right_to_left(Align::Center)
            } else {
                Layout::left_to_right(Align::Center)
            };
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 36.0),
                layout,
                |ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (tab, label_key, warn_dot) in tabs {
                        let active = state.settings_subtab == tab;
                        let fill = if active {
                            ACCENT
                        } else {
                            Color32::TRANSPARENT
                        };
                        let fg = if active { ACCENT_DARK } else { TEXT_MUTED };
                        let text = if warn_dot {
                            format!("• {}", tr(lang, label_key))
                        } else {
                            tr(lang, label_key).to_string()
                        };
                        let btn = egui::Button::new(
                            RichText::new(text).size(12.5).strong().color(fg),
                        )
                        .fill(fill)
                        .stroke(Stroke::NONE)
                        .corner_radius(10.0)
                        .min_size(egui::vec2(btn_w, 34.0));
                        if ui.add(btn).clicked() {
                            state.settings_subtab = tab;
                        }
                    }
                },
            );
        });
}

fn render_banner(
    ui: &mut egui::Ui,
    text: &str,
    bg: Color32,
    border: Color32,
    fg: Color32,
) {
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(12.0)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).size(12.5).color(fg));
        });
}

fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(16.0)
        .inner_margin(20.0)
}

fn section_header(ui: &mut egui::Ui, title: &str, badge: Option<(&str, Color32, Color32)>) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .family(title_font())
                .size(17.5)
                .color(TEXT_PRIMARY),
        );
        if let Some((text, bg, fg)) = badge {
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(bg)
                .corner_radius(12.0)
                .inner_margin(egui::Margin::symmetric(9, 3))
                .show(ui, |ui| {
                    ui.label(RichText::new(text).size(11.0).strong().color(fg));
                });
        }
    });
    ui.add_space(4.0);
    let (sep_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(sep_rect, 0.0, Color32::from_rgb(30, 40, 56));
    ui.add_space(8.0);
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(12.5).strong().color(ACCENT_DARK))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(10.0)
            .min_size(egui::vec2(104.0, 34.0)),
    )
}

fn secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(12.0).color(Color32::from_rgb(203, 213, 225)))
            .fill(SURFACE_ALT)
            .stroke(Stroke::new(1.0, Color32::from_rgb(46, 58, 78)))
            .corner_radius(10.0)
            .min_size(egui::vec2(84.0, 32.0)),
    )
}

fn danger_small_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(11.5).color(DANGER_TEXT))
            .fill(DANGER_BG)
            .stroke(Stroke::new(1.0, DANGER_BORDER))
            .corner_radius(8.0)
            .min_size(egui::vec2(56.0, 26.0)),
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
    let knob_col = if *value { ACCENT_DARK } else { Color32::from_rgb(203, 213, 225) };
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
    tip: Option<&str>,
    rtl: bool,
) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(SURFACE_ALT)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut lbl_resp = None;
            let row_layout = if rtl {
                Layout::right_to_left(Align::Center)
            } else {
                Layout::left_to_right(Align::Center)
            };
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
            if let (Some(t), Some(r)) = (tip, lbl_resp) {
                r.on_hover_text(t);
            }
        });
    changed
}

fn labeled_input(ui: &mut egui::Ui, label: &str, buf: &mut String, password: bool, tip: Option<&str>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let lbl = ui.label(RichText::new(label).size(11.5).color(TEXT_MUTED));
        let edit = egui::TextEdit::singleline(buf)
            .password(password)
            .margin(egui::Margin::symmetric(10, 7))
            .desired_width(ui.available_width());
        let resp = ui.add(edit);
        if let Some(t) = tip {
            lbl.on_hover_text(t);
            resp.on_hover_text(t);
        }
    });
}

fn labeled_combo(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    selected: &mut String,
    options: &[&str],
    tip: Option<&str>,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let lbl = ui.label(RichText::new(label).size(11.5).color(TEXT_MUTED));
        let resp = egui::ComboBox::from_id_salt(id_salt)
            .width(ui.available_width())
            .selected_text(selected.as_str())
            .show_ui(ui, |ui| {
                for opt in options {
                    ui.selectable_value(selected, (*opt).to_string(), *opt);
                }
            })
            .response;
        if let Some(t) = tip {
            lbl.on_hover_text(t);
            resp.on_hover_text(t);
        }
    });
}

fn render_network_tab(ui: &mut egui::Ui, state: &mut AppState, lang: Lang, rtl: bool) {
    // Card 1: Proxy Core
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "sec_proxy_core"), None);

        ui.columns(2, |cols| {
            labeled_input(
                &mut cols[0],
                tr(lang, "listen_addr"),
                &mut state.vpn_cfg_edit.proxy_listen,
                false,
                Some(tr(lang, "tip_listen")),
            );
            labeled_input(
                &mut cols[1],
                tr(lang, "custom_server_lbl"),
                &mut state.vpn_cfg_edit.proxy_server,
                false,
                None,
            );
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            labeled_input(
                &mut cols[0],
                tr(lang, "proxy_user_lbl"),
                &mut state.vpn_cfg_edit.proxy_username,
                false,
                None,
            );
            labeled_input(
                &mut cols[1],
                tr(lang, "proxy_pass_lbl"),
                &mut state.vpn_cfg_edit.proxy_password,
                true,
                None,
            );
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            labeled_combo(
                &mut cols[0],
                "transport_combo",
                tr(lang, "transport_label"),
                &mut state.vpn_cfg_edit.transport,
                &["h2", "h3", "auto"],
                Some(tr(lang, "tip_transport")),
            );
            labeled_combo(
                &mut cols[1],
                "ipver_combo",
                tr(lang, "ip_ver_label"),
                &mut state.vpn_cfg_edit.ip_version,
                &["auto", "ipv4", "ipv6"],
                Some(tr(lang, "tip_ip_ver")),
            );
        });
        ui.add_space(4.0);
        ui.columns(3, |cols| {
            labeled_input(
                &mut cols[0],
                tr(lang, "upstream_conns_lbl"),
                &mut state.vpn_cfg_edit.upstream_connections,
                false,
                None,
            );
            labeled_input(
                &mut cols[1],
                tr(lang, "max_conns_lbl"),
                &mut state.vpn_cfg_edit.max_connections,
                false,
                None,
            );
            labeled_input(
                &mut cols[2],
                tr(lang, "idle_sleep_lbl"),
                &mut state.vpn_cfg_edit.idle_sleep,
                false,
                None,
            );
        });
    });

    // Card 2: Relay & DPI Bypass
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "sec_relay_dpi"), None);

        toggle_row(
            ui,
            &mut state.vpn_cfg_edit.api_relay_enabled,
            tr(lang, "api_relay_lbl"),
            Some(tr(lang, "tip_api_relay")),
            rtl,
        );
        if state.vpn_cfg_edit.api_relay_enabled {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.vpn_cfg_edit.api_relay)
                        .hint_text(tr(lang, "api_relay_url_lbl"))
                        .margin(egui::Margin::symmetric(10, 7))
                        .desired_width(ui.available_width() - 120.0),
                );
                if secondary_button(ui, tr(lang, "btn_test_relay")).clicked() {
                    state.test_relay();
                }
            });
        }
        ui.add_space(4.0);
        toggle_row(
            ui,
            &mut state.vpn_cfg_edit.shared_relay_enabled,
            tr(lang, "shared_relay_lbl"),
            Some(tr(lang, "tip_api_relay")),
            rtl,
        );
        ui.add_space(4.0);
        toggle_row(
            ui,
            &mut state.vpn_cfg_edit.warp_enabled,
            tr(lang, "warp_enabled_lbl"),
            Some(tr(lang, "tip_warp")),
            rtl,
        );

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            labeled_combo(
                &mut cols[0],
                "ech_combo",
                tr(lang, "ech_lbl"),
                &mut state.vpn_cfg_edit.api_relay_ech,
                &["on", "auto", "off"],
                Some(tr(lang, "tip_ech")),
            );
            labeled_combo(
                &mut cols[1],
                "hello_combo",
                tr(lang, "hello_split_lbl"),
                &mut state.vpn_cfg_edit.hello_split,
                &["auto", "on", "off"],
                Some(tr(lang, "tip_hello_split")),
            );
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            labeled_input(
                &mut cols[0],
                tr(lang, "ech_cfg_lbl"),
                &mut state.vpn_cfg_edit.api_relay_ech_config,
                false,
                None,
            );
            labeled_input(
                &mut cols[1],
                tr(lang, "guardian_lbl"),
                &mut state.vpn_cfg_edit.guardian_endpoint,
                false,
                None,
            );
        });
    });

    // Card 3: Upstream Proxy
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "sec_upstream"), None);

        toggle_row(
            ui,
            &mut state.vpn_cfg_edit.upstream_proxy_enabled,
            tr(lang, "upstream_proxy_lbl"),
            Some(tr(lang, "tip_upstream")),
            rtl,
        );
        if state.vpn_cfg_edit.upstream_proxy_enabled {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.vpn_cfg_edit.upstream_proxy)
                        .hint_text("http://host:port or socks5://host:port")
                        .margin(egui::Margin::symmetric(10, 7))
                        .desired_width(ui.available_width() - 120.0),
                );
                if secondary_button(ui, tr(lang, "btn_test_upstream")).clicked() {
                    state.test_upstream_proxy();
                }
            });
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                labeled_input(
                    &mut cols[0],
                    tr(lang, "proxy_user_lbl"),
                    &mut state.vpn_cfg_edit.upstream_proxy_username,
                    false,
                    None,
                );
                labeled_input(
                    &mut cols[1],
                    tr(lang, "proxy_pass_lbl"),
                    &mut state.vpn_cfg_edit.upstream_proxy_password,
                    true,
                    None,
                );
            });
        }
    });

    // Bottom Save / Reset action bar
    ui.horizontal(|ui| {
        if primary_button(ui, tr(lang, "btn_save")).clicked() {
            state.save_vpn_settings();
        }
        if secondary_button(ui, tr(lang, "btn_reset")).clicked() {
            state.reset_vpn_settings();
        }
    });
}

fn render_routing_tab(ui: &mut egui::Ui, state: &mut AppState, lang: Lang, rtl: bool) {
    // Card 1: Smart Routing & Iran Clean List
    let badge = if state.vpn_cfg_edit.routing_enabled {
        Some((
            tr(lang, "iran_bypass_active"),
            Color32::from_rgba_unmultiplied(62, 232, 181, 24),
            Color32::from_rgb(110, 231, 183),
        ))
    } else {
        Some((
            tr(lang, "iran_bypass_inactive"),
            Color32::from_rgb(38, 46, 62),
            TEXT_MUTED,
        ))
    };

    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "routing_title"), badge);

        toggle_row(
            ui,
            &mut state.vpn_cfg_edit.routing_enabled,
            tr(lang, "routing_enabled_lbl"),
            Some(tr(lang, "tip_routing")),
            rtl,
        );
        ui.add_space(8.0);
        ui.columns(2, |cols| {
            labeled_input(
                &mut cols[0],
                tr(lang, "routing_region_lbl"),
                &mut state.vpn_cfg_edit.routing_region,
                false,
                None,
            );
            cols[1].vertical(|ui| {
                ui.add_space(20.0);
                ui.label(
                    RichText::new(tr(lang, "routing_default_hint"))
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
            });
        });

        ui.add_space(6.0);
        ui.label(RichText::new(tr(lang, "routing_direct_lbl")).size(11.5).color(TEXT_MUTED));
        ui.add(
            egui::TextEdit::multiline(&mut state.vpn_cfg_edit.routing_direct)
                .desired_rows(3)
                .margin(egui::Margin::symmetric(10, 8))
                .hint_text("geosite:ir, ext:iran.dat:ir, geoip:ir, geoip:private, domain:ir")
                .desired_width(ui.available_width()),
        );

        ui.add_space(6.0);
        ui.columns(2, |cols| {
            labeled_input(
                &mut cols[0],
                tr(lang, "routing_block_lbl"),
                &mut state.vpn_cfg_edit.routing_block,
                false,
                None,
            );
            labeled_input(
                &mut cols[1],
                tr(lang, "routing_proxy_lbl"),
                &mut state.vpn_cfg_edit.routing_proxy,
                false,
                None,
            );
        });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, tr(lang, "btn_save")).clicked() {
                state.save_vpn_settings();
            }
            if secondary_button(ui, tr(lang, "btn_reset_iran_routing")).clicked() {
                state.reset_routing_to_iran_default();
            }
            if secondary_button(ui, tr(lang, "btn_update_routing")).clicked() {
                state.update_routing();
            }
        });

        ui.add_space(10.0);
        egui::Frame::new()
            .fill(SURFACE_ALT)
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr(lang, "routing_test_lbl")).size(11.5).color(TEXT_MUTED));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut state.routing_test_target)
                            .hint_text("digikala.com / google.com")
                            .margin(egui::Margin::symmetric(10, 6))
                            .desired_width(ui.available_width() - 120.0),
                    );
                    if secondary_button(ui, tr(lang, "btn_test_routing")).clicked() {
                        state.test_routing();
                    }
                });
                if let Some(res) = &state.routing_test_result {
                    ui.add_space(4.0);
                    ui.label(RichText::new(res).monospace().size(11.5).color(INFO_TEXT));
                }
            });
    });

    // Card 2: DNS
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "dns_title"), None);

        ui.label(RichText::new(tr(lang, "dns_servers_lbl")).size(11.5).color(TEXT_MUTED));
        ui.add(
            egui::TextEdit::multiline(&mut state.vpn_cfg_edit.dns_servers)
                .desired_rows(2)
                .margin(egui::Margin::symmetric(10, 8))
                .desired_width(ui.available_width()),
        )
        .on_hover_text(tr(lang, "tip_dns"));
        ui.add_space(6.0);
        toggle_row(
            ui,
            &mut state.vpn_cfg_edit.dns_fallback,
            tr(lang, "dns_fallback_lbl"),
            Some(tr(lang, "tip_dns")),
            rtl,
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary_button(ui, tr(lang, "btn_save")).clicked() {
                state.save_vpn_settings();
            }
            if secondary_button(ui, tr(lang, "btn_test_dns")).clicked() {
                state.test_dns();
            }
        });
    });
}

fn small_secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(11.5)
                .color(Color32::from_rgb(203, 213, 225)),
        )
        .fill(Color32::from_rgb(30, 40, 56))
        .stroke(Stroke::new(1.0, Color32::from_rgb(48, 60, 80)))
        .corner_radius(8.0)
        .min_size(egui::vec2(64.0, 28.0)),
    )
}

fn small_accent_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(11.5).strong().color(ACCENT))
            .fill(Color32::from_rgba_unmultiplied(62, 232, 181, 22))
            .stroke(Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(62, 232, 181, 80),
            ))
            .corner_radius(8.0)
            .min_size(egui::vec2(64.0, 28.0)),
    )
}

fn arrow_icon_button(ui: &mut egui::Ui, up: bool, enabled: bool) -> egui::Response {
    let size = egui::vec2(28.0, 28.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && resp.hovered();
    let bg = if hovered {
        Color32::from_rgb(44, 56, 76)
    } else {
        Color32::from_rgb(30, 40, 56)
    };
    let fg = if enabled {
        Color32::from_rgb(203, 213, 225)
    } else {
        Color32::from_rgb(71, 85, 105)
    };
    ui.painter().rect_filled(rect, 8.0, bg);
    ui.painter().rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, Color32::from_rgb(48, 60, 80)),
        egui::StrokeKind::Inside,
    );
    let c = rect.center();
    let dy = if up { -2.5 } else { 2.5 };
    let stroke = egui::Stroke::new(1.8, fg);
    ui.painter()
        .line_segment([c + egui::vec2(-4.5, -dy), c + egui::vec2(0.0, dy)], stroke);
    ui.painter()
        .line_segment([c + egui::vec2(4.5, -dy), c + egui::vec2(0.0, dy)], stroke);
    resp
}

fn render_accounts_tab(ui: &mut egui::Ui, state: &mut AppState, lang: Lang, rtl: bool) {
    // Card 1: Existing Accounts + Add Account CTA
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let head_layout = if rtl {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 36.0), head_layout, |ui| {
            ui.label(
                RichText::new(tr(lang, "accounts_title"))
                    .family(title_font())
                    .size(17.5)
                    .color(TEXT_PRIMARY),
            );
            let btn_layout = if rtl {
                Layout::left_to_right(Align::Center)
            } else {
                Layout::right_to_left(Align::Center)
            };
            ui.with_layout(btn_layout, |ui| {
                if primary_button(ui, tr(lang, "btn_add_account")).clicked() {
                    state.signin_error = None;
                    state.signin_message = None;
                    state.show_signin_modal = true;
                }
            });
        });
        ui.add_space(4.0);
        let (sep_rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(sep_rect, 0.0, Color32::from_rgb(30, 40, 56));
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(RichText::new(tr(lang, "switch_threshold_lbl")).size(12.0).color(TEXT_MUTED));
            ui.add(
                egui::TextEdit::singleline(&mut state.vpn_cfg_edit.switch_threshold_percent)
                    .margin(egui::Margin::symmetric(8, 5))
                    .desired_width(60.0),
            );
            if secondary_button(ui, tr(lang, "btn_save")).clicked() {
                state.save_vpn_settings();
            }
        });
        ui.add_space(10.0);

        if let Some(acc) = &state.accounts_info {
            if acc.accounts.is_empty() {
                ui.label(RichText::new(tr(lang, "no_accounts_hint")).size(12.5).color(TEXT_MUTED));
            }
            let items = acc.accounts.clone();
            let count = items.len();
            for (i, a) in items.iter().enumerate() {
                let border_col = if a.active {
                    Color32::from_rgba_unmultiplied(62, 232, 181, 80)
                } else {
                    Color32::from_rgb(38, 49, 66)
                };
                egui::Frame::new()
                    .fill(SURFACE_ALT)
                    .stroke(Stroke::new(1.0, border_col))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.allocate_ui_with_layout(
                            egui::vec2(ui.available_width(), 32.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                let mut en = a.enabled;
                                if ui.checkbox(&mut en, "").changed() {
                                    state.toggle_account_enabled(&a.id, en);
                                }
                                let dot = if a.active { "●" } else { "○" };
                                let col = if a.active { ACCENT } else { TEXT_MUTED };
                                ui.label(RichText::new(dot).color(col).strong());
                                ui.label(
                                    RichText::new(&a.email)
                                        .size(13.0)
                                        .strong()
                                        .color(if a.active { TEXT_PRIMARY } else { TEXT_MUTED }),
                                );
                                if let Some(status) =
                                    a.status.as_deref().map(str::trim).filter(|s| !s.is_empty())
                                {
                                    ui.label(
                                        RichText::new(format!("[{status}]"))
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                }
                                if a.quota_unlimited == Some(true) {
                                    ui.label(
                                        RichText::new("∞")
                                            .size(13.0)
                                            .strong()
                                            .color(INFO_TEXT),
                                    )
                                    .on_hover_text("Unlimited");
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if danger_small_button(ui, tr(lang, "btn_delete")).clicked() {
                                        state.delete_account(&a.id);
                                    }
                                    if small_secondary_button(ui, tr(lang, "btn_refresh")).clicked() {
                                        state.refresh_account(&a.id);
                                    }
                                    if !a.active
                                        && small_accent_button(ui, tr(lang, "btn_activate")).clicked()
                                    {
                                        state.activate_account(&a.id);
                                    }
                                    let can_down = i + 1 < count;
                                    if arrow_icon_button(ui, false, can_down)
                                        .on_hover_text("Move down")
                                        .clicked()
                                        && can_down
                                    {
                                        let mut new_ids: Vec<String> =
                                            items.iter().map(|x| x.id.clone()).collect();
                                        new_ids.swap(i, i + 1);
                                        state.reorder_accounts(new_ids);
                                    }
                                    let can_up = i > 0;
                                    if arrow_icon_button(ui, true, can_up)
                                        .on_hover_text("Move up")
                                        .clicked()
                                        && can_up
                                    {
                                        let mut new_ids: Vec<String> =
                                            items.iter().map(|x| x.id.clone()).collect();
                                        new_ids.swap(i, i - 1);
                                        state.reorder_accounts(new_ids);
                                    }
                                });
                            },
                        );
                    });
                ui.add_space(6.0);
            }
        } else {
            ui.label(RichText::new(tr(lang, "no_accounts_hint")).size(12.5).color(TEXT_MUTED));
        }

        if let Some(msg) = &state.signin_message {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(12.0).color(ACCENT));
        }
    });

    // Card 2: Backup & Restore
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "sec_backup"), None);

        ui.horizontal(|ui| {
            if secondary_button(ui, tr(lang, "btn_export_backup")).clicked() {
                state.export_backup();
            }
            if secondary_button(ui, tr(lang, "btn_import_backup")).clicked() {
                state.import_backup();
            }
        });
        if !state.backup_json_text.is_empty() {
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::multiline(&mut state.backup_json_text)
                    .desired_rows(3)
                    .margin(egui::Margin::symmetric(10, 8))
                    .desired_width(ui.available_width()),
            );
        }
    });
}

pub fn render_signin_modal(ctx: &egui::Context, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
    if !state.signin_busy && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.show_signin_modal = false;
        return;
    }

    let screen_rect = ctx.content_rect();
    egui::Area::new(egui::Id::new("signin_modal_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_response(screen_rect.size(), egui::Sense::click());
            ui.painter().rect_filled(
                screen_rect,
                0.0,
                Color32::from_rgba_unmultiplied(7, 10, 16, 185),
            );
            if resp.clicked() && !state.signin_busy {
                state.show_signin_modal = false;
            }
        });

    egui::Area::new(egui::Id::new("signin_modal_card"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(19, 25, 36))
                .stroke(Stroke::new(1.0, Color32::from_rgb(44, 56, 76)))
                .corner_radius(18.0)
                .inner_margin(egui::Margin::symmetric(26, 24))
                .shadow(egui::Shadow {
                    offset: [0, 16],
                    blur: 40,
                    spread: 0,
                    color: Color32::from_rgba_unmultiplied(0, 0, 0, 165),
                })
                .show(ui, |ui| {
                    ui.set_width(420.0);
                    with_rtl_layout(ui, lang, |ui| {
                        let top_layout = if rtl {
                            Layout::right_to_left(Align::Center)
                        } else {
                            Layout::left_to_right(Align::Center)
                        };
                        ui.allocate_ui_with_layout(
                            egui::vec2(ui.available_width(), 34.0),
                            top_layout,
                            |ui| {
                                ui.label(
                                    RichText::new(tr(lang, "signin_title"))
                                        .family(title_font())
                                        .size(19.0)
                                        .color(TEXT_PRIMARY),
                                );
                                let close_layout = if rtl {
                                    Layout::left_to_right(Align::Center)
                                } else {
                                    Layout::right_to_left(Align::Center)
                                };
                                ui.with_layout(close_layout, |ui| {
                                    if !state.signin_busy
                                        && small_secondary_button(ui, tr(lang, "btn_close"))
                                            .clicked()
                                    {
                                        state.show_signin_modal = false;
                                    }
                                });
                            },
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(lang, "signin_modal_subtitle"))
                                .size(12.5)
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(14.0);

                        if state.signin_session_id.is_none() {
                            ui.add_enabled_ui(!state.signin_busy, |ui| {
                                labeled_input(
                                    ui,
                                    tr(lang, "email_lbl"),
                                    &mut state.signin_email,
                                    false,
                                    None,
                                );
                                ui.add_space(6.0);
                                labeled_input(
                                    ui,
                                    tr(lang, "password_lbl"),
                                    &mut state.signin_password,
                                    true,
                                    None,
                                );
                            });
                            ui.add_space(14.0);

                            let min_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn_signin_email"))
                                    .size(13.0)
                                    .strong()
                                    .color(ACCENT_DARK),
                            )
                            .fill(ACCENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(11.0)
                            .min_size(egui::vec2(ui.available_width(), 40.0));
                            ui.add_enabled_ui(!state.signin_busy, |ui| {
                                if ui.add(min_btn).clicked() {
                                    state.start_signin_email();
                                }
                                ui.add_space(8.0);
                                let br_btn = egui::Button::new(
                                    RichText::new(tr(lang, "btn_signin_browser"))
                                        .size(12.5)
                                        .color(Color32::from_rgb(203, 213, 225)),
                                )
                                .fill(SURFACE_ALT)
                                .stroke(Stroke::new(1.0, Color32::from_rgb(48, 60, 80)))
                                .corner_radius(11.0)
                                .min_size(egui::vec2(ui.available_width(), 38.0));
                                if ui.add(br_btn).clicked() {
                                    state.start_signin_browser();
                                }
                            });
                            if state.signin_busy {
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        RichText::new("...")
                                            .size(12.0)
                                            .color(INFO_TEXT),
                                    );
                                });
                            }
                        } else {
                            let step = state.signin_step.as_deref().unwrap_or("working");
                            if step == "working" {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    if secondary_button(ui, tr(lang, "btn_cancel")).clicked() {
                                        state.cancel_signin();
                                    }
                                });
                            } else if step == "need_email_link" {
                                ui.horizontal(|ui| {
                                    ui.add_enabled_ui(!state.signin_busy, |ui| {
                                        if primary_button(ui, tr(lang, "btn_opened_link")).clicked() {
                                            state.submit_signin_step_value("continue".to_string());
                                        }
                                    });
                                    if secondary_button(ui, tr(lang, "btn_cancel")).clicked() {
                                        state.cancel_signin();
                                    }
                                });
                            } else {
                                if step == "need_captcha" {
                                    if state.signin_captcha_texture.is_none() {
                                        if let Some(bytes) = &state.signin_captcha_bytes {
                                            if let Ok(img) = image::load_from_memory(bytes) {
                                                let rgba = img.to_rgba8();
                                                let size =
                                                    [rgba.width() as usize, rgba.height() as usize];
                                                let color_img =
                                                    egui::ColorImage::from_rgba_unmultiplied(
                                                        size,
                                                        rgba.as_raw(),
                                                    );
                                                let tex = ui.ctx().load_texture(
                                                    format!(
                                                        "signin_captcha_{}",
                                                        state.signin_captcha_seq
                                                    ),
                                                    color_img,
                                                    egui::TextureOptions::LINEAR,
                                                );
                                                state.signin_captcha_texture = Some(tex);
                                            }
                                        }
                                    }
                                    if let Some(tex) = &state.signin_captcha_texture {
                                        egui::Frame::new()
                                            .fill(Color32::WHITE)
                                            .corner_radius(10.0)
                                            .inner_margin(8.0)
                                            .show(ui, |ui| {
                                                ui.add(
                                                    egui::Image::from_texture(tex).max_width(300.0),
                                                );
                                            });
                                        ui.add_space(8.0);
                                    } else if let (Some(uri), Some(bytes)) =
                                        (&state.signin_captcha_uri, &state.signin_captcha_bytes)
                                    {
                                        egui::Frame::new()
                                            .fill(Color32::WHITE)
                                            .corner_radius(10.0)
                                            .inner_margin(8.0)
                                            .show(ui, |ui| {
                                                ui.add(
                                                    egui::Image::from_bytes(
                                                        uri.clone(),
                                                        bytes.clone(),
                                                    )
                                                    .max_width(300.0),
                                                );
                                            });
                                        ui.add_space(8.0);
                                    }
                                }
                                let lbl_key = match step {
                                    "need_email_code" => "signin_step_need_email_code",
                                    "need_totp" => "signin_step_need_totp",
                                    "need_unblock_code" => "signin_step_need_unblock_code",
                                    "need_captcha" => "signin_step_need_captcha",
                                    _ => "code_lbl",
                                };
                                ui.label(
                                    RichText::new(tr(lang, lbl_key)).size(12.0).color(TEXT_MUTED),
                                );
                                ui.add_space(4.0);
                                let code_resp = ui.add(
                                    egui::TextEdit::singleline(&mut state.signin_code)
                                        .margin(egui::Margin::symmetric(10, 7))
                                        .desired_width(ui.available_width()),
                                );
                                let enter_pressed = code_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    ui.add_enabled_ui(!state.signin_busy, |ui| {
                                        if primary_button(ui, tr(lang, "btn_submit_code")).clicked()
                                            || enter_pressed
                                        {
                                            state.submit_signin_code();
                                        }
                                    });
                                    if secondary_button(ui, tr(lang, "btn_cancel")).clicked() {
                                        state.cancel_signin();
                                    }
                                });
                            }
                        }

                        if let Some(err) = &state.signin_error {
                            ui.add_space(10.0);
                            render_banner(
                                ui,
                                err,
                                DANGER_BG,
                                DANGER_BORDER,
                                DANGER_TEXT,
                            );
                        }
                        if let Some(msg) = &state.signin_message {
                            ui.add_space(10.0);
                            render_banner(
                                ui,
                                msg,
                                Color32::from_rgba_unmultiplied(62, 232, 181, 22),
                                Color32::from_rgba_unmultiplied(62, 232, 181, 80),
                                ACCENT,
                            );
                        }
                    });
                });
        });
}

fn render_system_tab(ui: &mut egui::Ui, state: &mut AppState, lang: Lang, rtl: bool) {
    // Card 1: WARP Diagnostics
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let warp_badge = state.warp_info.as_ref().map(|w| {
            if w.active {
                (
                    "Active",
                    Color32::from_rgba_unmultiplied(62, 232, 181, 24),
                    ACCENT,
                )
            } else {
                ("Idle", Color32::from_rgb(38, 46, 62), TEXT_MUTED)
            }
        });
        section_header(ui, tr(lang, "warp_title"), warp_badge);

        if let Some(w) = &state.warp_info {
            egui::Frame::new()
                .fill(SURFACE_ALT)
                .corner_radius(10.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!(
                            "Available: {}  •  Colo: {} ({})  •  Latency: {}",
                            w.available, w.colo, w.colo_city, w.latency
                        ))
                        .size(12.0)
                        .color(Color32::from_rgb(203, 213, 225)),
                    );
                    if !w.exit.is_empty() {
                        ui.label(RichText::new(format!("Exit: {}", w.exit)).size(11.5).color(INFO_TEXT));
                    }
                });
            ui.add_space(6.0);
        }
        ui.horizontal(|ui| {
            if secondary_button(ui, tr(lang, "btn_test_warp")).clicked() {
                state.test_warp();
            }
            if danger_small_button(ui, tr(lang, "btn_clear_warp")).clicked() {
                state.clear_warp();
            }
        });
    });

    // Card 2: TUN Programs
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "tun_title"), None);

        if state.tun_programs.is_empty() {
            ui.label(RichText::new(tr(lang, "no_tun_programs")).size(12.0).color(TEXT_MUTED));
        } else {
            egui::ScrollArea::vertical()
                .id_salt("tun_programs_scroll")
                .max_height(130.0)
                .show(ui, |ui| {
                    for p in state.tun_programs.iter().take(20) {
                        ui.label(
                            RichText::new(format!("{} — {}", p.name, p.path))
                                .size(12.0)
                                .color(TEXT_MUTED),
                        );
                    }
                });
        }
    });

    // Card 3: Active Connections & Logs
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_header(ui, tr(lang, "logs_title"), None);

        if toggle_row(
            ui,
            &mut state.vpn_cfg_edit.verbose_logging,
            tr(lang, "verbose_log_lbl"),
            None,
            rtl,
        ) {
            state.save_vpn_settings();
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if secondary_button(ui, tr(lang, "btn_test_dns")).clicked() {
                state.test_dns();
            }
            if secondary_button(ui, tr(lang, "btn_refresh_conns")).clicked() {
                state.refresh_connections();
            }
        });

        if let Some(conns) = &state.active_connections_text {
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(Color32::from_rgb(12, 16, 24))
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(10.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .id_salt("active_conns_scroll")
                        .max_height(100.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new(conns).monospace().size(11.0).color(INFO_TEXT));
                        });
                });
        }

        ui.add_space(8.0);
        egui::Frame::new()
            .fill(Color32::from_rgb(12, 16, 24))
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(10.0)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if state.vpn_logs.is_empty() {
                    ui.label(RichText::new(tr(lang, "no_logs")).size(12.0).color(TEXT_MUTED));
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt("vpn_logs_scroll")
                        .max_height(180.0)
                        .show(ui, |ui| {
                            for line in state.vpn_logs.iter().rev().take(60).rev() {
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
}
