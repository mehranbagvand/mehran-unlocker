use eframe::egui::{self, Color32, RichText, Stroke};

use crate::i18n::{title_font, tr, with_rtl_layout, Lang};
use crate::orchestrator::{ConnectParams, NetworkMode};
use crate::ui::AppState;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            render_hero_card(ui, state, lang);
            ui.add_space(14.0);

            ui.columns(2, |cols| {
                render_location_card(&mut cols[0], state, lang);
                render_mode_card(&mut cols[1], state, lang);
            });
        });
    });
}

fn card_frame(accent: Option<Color32>) -> egui::Frame {
    egui::Frame::group(&egui::Style::default())
        .fill(Color32::from_rgb(18, 24, 34))
        .stroke(Stroke::new(
            1.0,
            accent.unwrap_or_else(|| Color32::from_rgb(35, 46, 65)),
        ))
        .corner_radius(16.0)
        .inner_margin(18.0)
}

fn pill(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(20.0)
        .inner_margin(egui::Margin::symmetric(11, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).strong().color(fg));
        });
}

fn render_hero_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let vpn_up = state
        .vpn_status
        .as_ref()
        .map(|s| s.is_running())
        .unwrap_or(false);
    let unlocker_up = state
        .unlocker_status
        .as_ref()
        .map(|s| s.client_patch.is_on())
        .unwrap_or(false);
    let busy = state.orchestrator_rx.is_some();

    let border_accent = if vpn_up {
        Some(Color32::from_rgb(16, 120, 88))
    } else {
        None
    };

    card_frame(border_accent).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            // Multi-ring Hero Power Button
            let size = egui::vec2(124.0, 124.0);
            let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
            let hovered = response.hovered() && !busy;

            let (ring_col, outer_glow, inner_glow, fill_col) = if busy {
                (
                    Color32::from_rgb(56, 189, 248),
                    Color32::from_rgba_unmultiplied(56, 189, 248, 22),
                    Color32::from_rgba_unmultiplied(56, 189, 248, 44),
                    Color32::from_rgb(20, 34, 54),
                )
            } else if vpn_up {
                (
                    Color32::from_rgb(16, 185, 129),
                    Color32::from_rgba_unmultiplied(16, 185, 129, if hovered { 42 } else { 24 }),
                    Color32::from_rgba_unmultiplied(16, 185, 129, if hovered { 75 } else { 46 }),
                    Color32::from_rgb(12, 48, 39),
                )
            } else {
                (
                    Color32::from_rgb(56, 189, 248),
                    Color32::from_rgba_unmultiplied(56, 189, 248, if hovered { 38 } else { 18 }),
                    Color32::from_rgba_unmultiplied(56, 189, 248, if hovered { 64 } else { 32 }),
                    Color32::from_rgb(19, 30, 46),
                )
            };

            let painter = ui.painter();
            let center = rect.center();
            painter.circle_filled(center, 58.0, outer_glow);
            painter.circle_filled(center, 49.0, inner_glow);
            painter.circle_filled(center, 42.0, fill_col);
            painter.circle_stroke(center, 42.0, Stroke::new(2.5, ring_col));

            painter.circle_stroke(center + egui::vec2(0.0, 2.5), 14.0, Stroke::new(2.8, ring_col));
            painter.line_segment(
                [center - egui::vec2(0.0, 16.0), center - egui::vec2(0.0, 1.5)],
                Stroke::new(3.2, ring_col),
            );

            if response.clicked() && !busy {
                if !vpn_up {
                    let params = ConnectParams {
                        auto_location: state.auto_location,
                        location_code: state.selected_location.clone(),
                        mode: state.network_mode,
                        enable_unlocker_proxy: state.enable_unlocker_proxy,
                        enable_sign_in_unlock: state.enable_sign_in_unlock,
                    };
                    state.start_connect_and_unlock(params);
                } else {
                    state.start_disconnect(false);
                }
            }

            ui.add_space(18.0);

            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    let headline = if vpn_up {
                        tr(lang, "vpn_connected")
                    } else {
                        tr(lang, "vpn_ready")
                    };
                    let headline_col = if vpn_up {
                        Color32::from_rgb(110, 231, 183)
                    } else {
                        Color32::from_rgb(241, 245, 249)
                    };
                    if let Some(st) = &state.vpn_status {
                        state.flags.show(ui, &st.selection, egui::vec2(28.0, 20.0));
                    }
                    ui.label(
                        RichText::new(headline)
                            .family(title_font())
                            .size(21.0)
                            .color(headline_col),
                    );

                    ui.add_space(8.0);
                    if unlocker_up {
                        pill(
                            ui,
                            tr(lang, "unlocker_active"),
                            Color32::from_rgb(16, 78, 60),
                            Color32::from_rgb(110, 231, 183),
                        );
                    } else {
                        pill(
                            ui,
                            tr(lang, "unlocker_inactive"),
                            Color32::from_rgb(68, 52, 24),
                            Color32::from_rgb(253, 224, 71),
                        );
                    }
                });

                ui.add_space(10.0);

                // 4 Metric Tiles
                let loc_val = state
                    .vpn_status
                    .as_ref()
                    .map(|s| {
                        if !s.selection_name.is_empty() {
                            format!("{} ({})", s.selection_name, s.selection)
                        } else if !s.selection.is_empty() {
                            s.selection.clone()
                        } else {
                            "-".to_string()
                        }
                    })
                    .unwrap_or_else(|| "-".to_string());
                let ip_val = state
                    .vpn_status
                    .as_ref()
                    .and_then(|s| s.exit.as_ref())
                    .map(|e| if e.ipv4.is_empty() { "-".to_string() } else { e.ipv4.clone() })
                    .unwrap_or_else(|| "-".to_string());
                let proxy_val = state
                    .vpn_status
                    .as_ref()
                    .map(|s| s.proxy_addr())
                    .unwrap_or_else(|| "127.0.0.1:10808".to_string());
                let proto_val = state
                    .vpn_status
                    .as_ref()
                    .map(|s| {
                        if s.proxy.transport.is_empty() {
                            "h2".to_string()
                        } else {
                            s.proxy.transport.to_uppercase()
                        }
                    })
                    .unwrap_or_else(|| "H2".to_string());

                ui.columns(4, |cols| {
                    metric_tile(&mut cols[0], tr(lang, "active_location"), &loc_val);
                    metric_tile(&mut cols[1], tr(lang, "exit_ip"), &ip_val);
                    metric_tile(&mut cols[2], tr(lang, "proxy_port"), &proxy_val);
                    metric_tile(&mut cols[3], tr(lang, "transport_label"), &proto_val);
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let btn_label = if busy {
                        tr(lang, "btn_connecting")
                    } else if vpn_up {
                        tr(lang, "btn_disconnect")
                    } else {
                        tr(lang, "btn_connect_unlock")
                    };
                    let btn_fill = if vpn_up {
                        Color32::from_rgb(220, 38, 38)
                    } else {
                        Color32::from_rgb(16, 185, 129)
                    };
                    ui.add_enabled_ui(!busy, |ui| {
                        let btn = egui::Button::new(
                            RichText::new(btn_label).size(14.5).strong().color(Color32::WHITE),
                        )
                        .fill(btn_fill)
                        .corner_radius(10.0)
                        .min_size(egui::vec2(190.0, 38.0));
                        if ui.add(btn).clicked() {
                            if !vpn_up {
                                let params = ConnectParams {
                                    auto_location: state.auto_location,
                                    location_code: state.selected_location.clone(),
                                    mode: state.network_mode,
                                    enable_unlocker_proxy: state.enable_unlocker_proxy,
                                    enable_sign_in_unlock: state.enable_sign_in_unlock,
                                };
                                state.start_connect_and_unlock(params);
                            } else {
                                state.start_disconnect(false);
                            }
                        }
                    });

                    if busy {
                        ui.add_space(6.0);
                        ui.spinner();
                        if let Some(step) = &state.orchestrator_progress {
                            ui.label(
                                RichText::new(tr(lang, step_key(step)))
                                    .color(Color32::from_rgb(96, 165, 250)),
                            );
                        }
                    }
                });

                if let Some(err) = &state.last_error {
                    ui.add_space(6.0);
                    ui.label(RichText::new(err).color(Color32::from_rgb(248, 113, 113)));
                }
            });
        });
    });
}

fn metric_tile(ui: &mut egui::Ui, label: &str, value: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(24, 32, 46))
        .stroke(Stroke::new(1.0, Color32::from_rgb(36, 48, 68)))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(label)
                    .size(11.0)
                    .color(Color32::from_rgb(148, 163, 184)),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(value)
                    .size(13.0)
                    .strong()
                    .color(Color32::from_rgb(241, 245, 249)),
            );
        });
}

fn render_location_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame(None).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "location_title"))
                    .family(title_font())
                    .size(17.0)
                    .color(Color32::from_rgb(241, 245, 249)),
            );
            if !state.locations.is_empty() {
                pill(
                    ui,
                    &format!("{} {}", state.locations.len(), tr(lang, "servers_count")),
                    Color32::from_rgb(28, 38, 54),
                    Color32::from_rgb(148, 163, 184),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if state.pinging {
                    ui.spinner();
                    ui.label(
                        RichText::new(tr(lang, "pinging"))
                            .size(12.0)
                            .color(Color32::from_rgb(96, 165, 250)),
                    );
                } else {
                    let pbtn = egui::Button::new(
                        RichText::new(tr(lang, "ping_servers"))
                            .size(12.5)
                            .strong()
                            .color(Color32::from_rgb(56, 189, 248)),
                    )
                    .fill(Color32::from_rgb(22, 34, 50))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(14, 116, 144)))
                    .corner_radius(8.0);
                    if ui.add(pbtn).clicked() {
                        state.trigger_ping_locations();
                    }
                }
            });
        });
        ui.add_space(8.0);

        // Styled Auto-Location Card
        egui::Frame::new()
            .fill(if state.auto_location {
                Color32::from_rgb(16, 48, 66)
            } else {
                Color32::from_rgb(24, 32, 46)
            })
            .stroke(Stroke::new(
                1.0,
                if state.auto_location {
                    Color32::from_rgb(14, 116, 144)
                } else {
                    Color32::from_rgb(36, 48, 68)
                },
            ))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.checkbox(&mut state.auto_location, tr(lang, "auto_location"));
            });

        ui.add_space(8.0);
        ui.add(
            egui::TextEdit::singleline(&mut state.location_search)
                .hint_text(tr(lang, "search_location"))
                .desired_width(ui.available_width()),
        );
        ui.add_space(8.0);

        let query = state.location_search.trim().to_lowercase();
        egui::ScrollArea::vertical()
            .id_salt("locations_list_scroll")
            .max_height(265.0)
            .show(ui, |ui| {
                if state.locations.is_empty() {
                    ui.label(
                        RichText::new(tr(lang, "no_locations"))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    return;
                }
                for loc in &state.locations {
                    if !query.is_empty()
                        && !loc.name.to_lowercase().contains(&query)
                        && !loc.city.to_lowercase().contains(&query)
                        && !loc.code.to_lowercase().contains(&query)
                    {
                        continue;
                    }
                    let selected = !state.auto_location && state.selected_location == loc.code;
                    let fill = if selected {
                        Color32::from_rgb(16, 56, 78)
                    } else {
                        Color32::from_rgb(24, 32, 46)
                    };
                    let stroke = if selected {
                        Stroke::new(1.0, Color32::from_rgb(56, 189, 248))
                    } else {
                        Stroke::new(1.0, Color32::from_rgb(33, 43, 60))
                    };

                    let row_res = egui::Frame::new()
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                if !state.flags.show(ui, &loc.code, egui::vec2(24.0, 17.0)) {
                                    egui::Frame::new()
                                        .fill(Color32::from_rgb(30, 41, 59))
                                        .corner_radius(6.0)
                                        .inner_margin(egui::Margin::symmetric(7, 3))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(&loc.code)
                                                    .size(11.5)
                                                    .strong()
                                                    .color(Color32::from_rgb(56, 189, 248)),
                                            );
                                        });
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!("{} — {}", loc.name, loc.city))
                                        .size(13.0)
                                        .color(Color32::from_rgb(241, 245, 249)),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if selected {
                                            let (cr, _) = ui.allocate_exact_size(
                                                egui::vec2(14.0, 14.0),
                                                egui::Sense::hover(),
                                            );
                                            let c = cr.center();
                                            let p = ui.painter();
                                            let st = Stroke::new(2.0, Color32::from_rgb(56, 189, 248));
                                            p.line_segment(
                                                [egui::pos2(c.x - 4.5, c.y), egui::pos2(c.x - 1.0, c.y + 3.5)],
                                                st,
                                            );
                                            p.line_segment(
                                                [egui::pos2(c.x - 1.0, c.y + 3.5), egui::pos2(c.x + 5.0, c.y - 3.5)],
                                                st,
                                            );
                                        }
                                        if let Some(ms) = loc.latency() {
                                            let pcol = if ms < 160 {
                                                Color32::from_rgb(52, 211, 153)
                                            } else if ms < 350 {
                                                Color32::from_rgb(251, 191, 36)
                                            } else {
                                                Color32::from_rgb(248, 113, 113)
                                            };
                                            ui.label(
                                                RichText::new(format!("{ms} ms"))
                                                    .size(12.0)
                                                    .strong()
                                                    .color(pcol),
                                            );
                                        }
                                    },
                                );
                            });
                        })
                        .response
                        .interact(egui::Sense::click());

                    if row_res.clicked() {
                        state.auto_location = false;
                        state.selected_location = loc.code.clone();
                    }
                    ui.add_space(5.0);
                }
            });
    });
}

fn render_mode_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame(None).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "mode_title"))
                .family(title_font())
                .size(17.0)
                .color(Color32::from_rgb(241, 245, 249)),
        );
        ui.add_space(10.0);

        mode_option_card(
            ui,
            &mut state.network_mode,
            NetworkMode::SystemProxy,
            tr(lang, "mode_sys_proxy"),
            tr(lang, "mode_sys_proxy_desc"),
        );
        ui.add_space(6.0);
        mode_option_card(
            ui,
            &mut state.network_mode,
            NetworkMode::Tun,
            tr(lang, "mode_tun"),
            tr(lang, "mode_tun_desc"),
        );
        ui.add_space(6.0);
        mode_option_card(
            ui,
            &mut state.network_mode,
            NetworkMode::LocalProxyOnly,
            tr(lang, "mode_local"),
            tr(lang, "mode_local_desc"),
        );

        ui.add_space(14.0);
        ui.separator();
        ui.add_space(10.0);

        ui.checkbox(&mut state.enable_sign_in_unlock, tr(lang, "opt_signin_unlock"));
        ui.add_space(6.0);
        ui.checkbox(&mut state.enable_unlocker_proxy, tr(lang, "opt_bind_proxy"));
    });
}

fn mode_option_card(
    ui: &mut egui::Ui,
    current: &mut NetworkMode,
    target: NetworkMode,
    title: &str,
    desc: &str,
) {
    let selected = *current == target;
    let fill = if selected {
        Color32::from_rgb(16, 56, 78)
    } else {
        Color32::from_rgb(24, 32, 46)
    };
    let stroke = if selected {
        Stroke::new(1.2, Color32::from_rgb(56, 189, 248))
    } else {
        Stroke::new(1.0, Color32::from_rgb(36, 48, 68))
    };

    let resp = egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let dot_col = if selected {
                    Color32::from_rgb(56, 189, 248)
                } else {
                    Color32::from_rgb(71, 85, 105)
                };
                let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                ui.painter().circle_stroke(r.center(), 6.0, Stroke::new(1.8, dot_col));
                if selected {
                    ui.painter().circle_filled(r.center(), 3.2, dot_col);
                }
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .size(13.5)
                            .strong()
                            .color(Color32::from_rgb(241, 245, 249)),
                    );
                    ui.label(
                        RichText::new(desc)
                            .size(11.5)
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                });
            });
        })
        .response
        .interact(egui::Sense::click());

    if resp.clicked() {
        *current = target;
    }
}

fn step_key(step: &str) -> &'static str {
    match step {
        "step_wait_core" => "step_wait_core",
        "step_select_location" => "step_select_location",
        "step_apply_mode" => "step_apply_mode",
        "step_start_vpn" => "step_start_vpn",
        "step_unlock_signin" => "step_unlock_signin",
        "step_bind_proxy" => "step_bind_proxy",
        "step_disconnecting" => "step_disconnecting",
        _ => "btn_connecting",
    }
}
