use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use crate::i18n::{title_font, tr, with_rtl_layout, Lang};
use crate::orchestrator::{ConnectParams, NetworkMode};
use crate::ui::AppState;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            render_hero_card(ui, state, lang);
            ui.add_space(14.0);
            render_location_card(ui, state, lang);
        });
    });
}

/// Horizontal row bounded to content height (never stretches vertically in RTL).
fn rtl_row<R>(ui: &mut egui::Ui, rtl: bool, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        if rtl {
            ui.with_layout(Layout::right_to_left(Align::Center), add_contents)
                .inner
        } else {
            add_contents(ui)
        }
    })
    .inner
}

fn card_frame(accent: Option<Color32>) -> egui::Frame {
    egui::Frame::group(&egui::Style::default())
        .fill(Color32::from_rgb(18, 24, 34))
        .stroke(Stroke::new(
            1.0,
            accent.unwrap_or_else(|| Color32::from_rgb(35, 46, 65)),
        ))
        .corner_radius(16.0)
        .inner_margin(16.0)
}

fn pill(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(20.0)
        .inner_margin(egui::Margin::symmetric(11, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).strong().color(fg));
        });
}

fn render_hero_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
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
        Some(Color32::from_rgb(16, 130, 96))
    } else {
        Some(Color32::from_rgb(34, 52, 78))
    };

    card_frame(border_accent).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let draw_power = |ui: &mut egui::Ui, state: &mut AppState| {
                let size = egui::vec2(128.0, 128.0);
                let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
                let hovered = response.hovered() && !busy;

                let (ring_col, outer_glow, inner_glow, fill_col) = if busy {
                    (
                        Color32::from_rgb(56, 189, 248),
                        Color32::from_rgba_unmultiplied(56, 189, 248, 28),
                        Color32::from_rgba_unmultiplied(56, 189, 248, 52),
                        Color32::from_rgb(18, 32, 52),
                    )
                } else if vpn_up {
                    (
                        Color32::from_rgb(16, 185, 129),
                        Color32::from_rgba_unmultiplied(16, 185, 129, if hovered { 52 } else { 28 }),
                        Color32::from_rgba_unmultiplied(16, 185, 129, if hovered { 88 } else { 52 }),
                        Color32::from_rgb(10, 46, 37),
                    )
                } else {
                    (
                        Color32::from_rgb(56, 189, 248),
                        Color32::from_rgba_unmultiplied(56, 189, 248, if hovered { 46 } else { 22 }),
                        Color32::from_rgba_unmultiplied(56, 189, 248, if hovered { 76 } else { 38 }),
                        Color32::from_rgb(16, 26, 42),
                    )
                };

                let painter = ui.painter();
                let center = rect.center();
                // Outer ambient halo
                painter.circle_filled(center, 61.0, outer_glow);
                // Secondary orbital ring
                painter.circle_stroke(
                    center,
                    54.0,
                    Stroke::new(
                        1.4,
                        Color32::from_rgba_unmultiplied(
                            ring_col.r(),
                            ring_col.g(),
                            ring_col.b(),
                            90,
                        ),
                    ),
                );
                // Inner glow + glossy orb
                painter.circle_filled(center, 48.0, inner_glow);
                painter.circle_filled(center, 43.0, fill_col);
                painter.circle_stroke(center, 43.0, Stroke::new(2.8, ring_col));

                // Power icon shifted slightly up + status caption inside orb
                let icon_c = center - egui::vec2(0.0, 7.0);
                painter.circle_stroke(icon_c + egui::vec2(0.0, 2.0), 12.0, Stroke::new(2.6, ring_col));
                painter.line_segment(
                    [icon_c - egui::vec2(0.0, 14.0), icon_c - egui::vec2(0.0, 1.5)],
                    Stroke::new(3.0, ring_col),
                );
                let orb_text = if vpn_up {
                    tr(lang, "orb_connected")
                } else {
                    tr(lang, "orb_connect")
                };
                painter.text(
                    center + egui::vec2(0.0, 21.0),
                    egui::Align2::CENTER_CENTER,
                    orb_text,
                    egui::FontId::proportional(11.0),
                    ring_col,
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
            };

            if !rtl {
                draw_power(ui, state);
                ui.add_space(12.0);
            }

            let col_align = if rtl { Align::RIGHT } else { Align::LEFT };
            let info_w = (ui.available_width() - if rtl { 148.0 } else { 0.0 }).max(260.0);
            ui.allocate_ui_with_layout(egui::vec2(info_w, 0.0), Layout::top_down(col_align), |ui| {
                // Headline + Unlocker Badge
                rtl_row(ui, rtl, |ui| {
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
                        state.flags.show(ui, &st.selection, egui::vec2(26.0, 18.0));
                    }
                    ui.label(
                        RichText::new(headline)
                            .family(title_font())
                            .size(20.0)
                            .color(headline_col),
                    );
                    ui.add_space(6.0);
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

                ui.add_space(8.0);

                // 4 Compact Metric Tiles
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
                            "H2".to_string()
                        } else {
                            s.proxy.transport.to_uppercase()
                        }
                    })
                    .unwrap_or_else(|| "H2".to_string());

                ui.columns(4, |cols| {
                    metric_tile(&mut cols[0], tr(lang, "active_location"), &loc_val, rtl);
                    metric_tile(&mut cols[1], tr(lang, "exit_ip"), &ip_val, rtl);
                    metric_tile(&mut cols[2], tr(lang, "proxy_port"), &proxy_val, rtl);
                    metric_tile(&mut cols[3], tr(lang, "transport_label"), &proto_val, rtl);
                });

                ui.add_space(10.0);

                // Compact Network Mode + Unlock Toggles inside Hero Card
                egui::Frame::new()
                    .fill(Color32::from_rgb(22, 29, 42))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(35, 46, 65)))
                    .corner_radius(10.0)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        rtl_row(ui, rtl, |ui| {
                            ui.label(
                                RichText::new(tr(lang, "mode_title"))
                                    .size(12.0)
                                    .strong()
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                            ui.add_space(6.0);
                            compact_mode_pill(
                                ui,
                                &mut state.network_mode,
                                NetworkMode::SystemProxy,
                                tr(lang, "mode_sys_proxy"),
                            );
                            compact_mode_pill(
                                ui,
                                &mut state.network_mode,
                                NetworkMode::Tun,
                                tr(lang, "mode_tun"),
                            );
                            compact_mode_pill(
                                ui,
                                &mut state.network_mode,
                                NetworkMode::LocalProxyOnly,
                                tr(lang, "mode_local"),
                            );
                        });
                        ui.add_space(6.0);
                        rtl_row(ui, rtl, |ui| {
                            ui.checkbox(
                                &mut state.enable_sign_in_unlock,
                                RichText::new(tr(lang, "opt_signin_unlock")).size(12.0),
                            );
                            ui.add_space(10.0);
                            ui.checkbox(
                                &mut state.enable_unlocker_proxy,
                                RichText::new(tr(lang, "opt_bind_proxy")).size(12.0),
                            );
                        });
                    });

                ui.add_space(10.0);

                // Action Row
                rtl_row(ui, rtl, |ui| {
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
                            RichText::new(btn_label).size(14.0).strong().color(Color32::WHITE),
                        )
                        .fill(btn_fill)
                        .corner_radius(10.0)
                        .min_size(egui::vec2(176.0, 36.0));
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

            if rtl {
                ui.add_space(12.0);
                draw_power(ui, state);
            }
        });
    });
}

fn compact_mode_pill(
    ui: &mut egui::Ui,
    current: &mut NetworkMode,
    target: NetworkMode,
    label: &str,
) {
    let selected = *current == target;
    let fill = if selected {
        Color32::from_rgb(14, 116, 144)
    } else {
        Color32::from_rgb(30, 41, 59)
    };
    let stroke = if selected {
        Stroke::new(1.0, Color32::from_rgb(56, 189, 248))
    } else {
        Stroke::new(1.0, Color32::from_rgb(44, 57, 79))
    };
    let btn = egui::Button::new(RichText::new(label).size(12.0).strong().color(Color32::WHITE))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(8.0)
        .min_size(egui::vec2(0.0, 28.0));
    if ui.add(btn).clicked() {
        *current = target;
    }
}

fn metric_tile(ui: &mut egui::Ui, label: &str, value: &str, rtl: bool) {
    let align = if rtl { Align::RIGHT } else { Align::LEFT };
    egui::Frame::new()
        .fill(Color32::from_rgb(23, 30, 44))
        .stroke(Stroke::new(1.0, Color32::from_rgb(35, 47, 67)))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(Layout::top_down(align), |ui| {
                ui.label(
                    RichText::new(label)
                        .size(10.5)
                        .color(Color32::from_rgb(148, 163, 184)),
                );
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(value)
                            .size(12.5)
                            .strong()
                            .color(Color32::from_rgb(241, 245, 249)),
                    )
                    .truncate(),
                );
            });
        });
}

fn render_location_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
    card_frame(None).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let loc_count = state.locations.len();
            let draw_title = |ui: &mut egui::Ui| {
                ui.label(
                    RichText::new(tr(lang, "location_title"))
                        .family(title_font())
                        .size(17.5)
                        .color(Color32::from_rgb(241, 245, 249)),
                );
                if loc_count > 0 {
                    ui.add_space(6.0);
                    pill(
                        ui,
                        &format!("{loc_count} {}", tr(lang, "servers_count")),
                        Color32::from_rgb(28, 38, 54),
                        Color32::from_rgb(148, 163, 184),
                    );
                }
            };
            let draw_ping = |ui: &mut egui::Ui, state: &mut AppState| {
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
            };

            if rtl {
                draw_ping(ui, state);
                ui.with_layout(Layout::right_to_left(Align::Center), draw_title);
            } else {
                draw_title(ui);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| draw_ping(ui, state));
            }
        });
        ui.add_space(10.0);

        // Auto-Location + Search Row (Responsive 2-column)
        ui.columns(2, |cols| {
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
                .inner_margin(egui::Margin::symmetric(10, 7))
                .show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    rtl_row(ui, rtl, |ui| {
                        ui.checkbox(&mut state.auto_location, tr(lang, "auto_location"));
                    });
                });

            cols[1].add(
                egui::TextEdit::singleline(&mut state.location_search)
                    .hint_text(tr(lang, "search_location"))
                    .desired_width(cols[1].available_width())
                    .margin(egui::Margin::symmetric(10, 8)),
            );
        });

        ui.add_space(10.0);

        let query = state.location_search.trim().to_lowercase();
        let filtered: Vec<_> = state
            .locations
            .iter()
            .filter(|loc| {
                query.is_empty()
                    || loc.name.to_lowercase().contains(&query)
                    || loc.city.to_lowercase().contains(&query)
                    || loc.code.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();

        let use_two_cols = ui.available_width() >= 540.0;

        egui::ScrollArea::vertical()
            .id_salt("locations_list_scroll")
            .max_height(280.0)
            .show(ui, |ui| {
                if filtered.is_empty() {
                    ui.label(
                        RichText::new(tr(lang, "no_locations"))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    return;
                }

                if use_two_cols {
                    for pair in filtered.chunks(2) {
                        ui.columns(2, |cols| {
                            render_location_row(&mut cols[0], state, &pair[0]);
                            if let Some(second) = pair.get(1) {
                                render_location_row(&mut cols[1], state, second);
                            }
                        });
                        ui.add_space(6.0);
                    }
                } else {
                    for loc in &filtered {
                        render_location_row(ui, state, loc);
                        ui.add_space(6.0);
                    }
                }
            });
    });
}

fn render_location_row(
    ui: &mut egui::Ui,
    state: &mut AppState,
    loc: &crate::vpn_client::LocationItem,
) {
    let selected = !state.auto_location && state.selected_location == loc.code;
    let fill = if selected {
        Color32::from_rgb(16, 56, 78)
    } else {
        Color32::from_rgb(23, 31, 45)
    };
    let stroke = if selected {
        Stroke::new(1.2, Color32::from_rgb(56, 189, 248))
    } else {
        Stroke::new(1.0, Color32::from_rgb(33, 44, 62))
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
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::from_rgb(56, 189, 248)),
                            );
                        });
                }
                ui.add_space(6.0);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if selected {
                        let (cr, _) =
                            ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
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
                                .size(11.5)
                                .strong()
                                .color(pcol),
                        );
                    }

                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let title = if loc.city.is_empty() || loc.city == loc.name {
                            loc.name.clone()
                        } else {
                            format!("{} — {}", loc.name, loc.city)
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(title)
                                    .size(12.5)
                                    .color(Color32::from_rgb(241, 245, 249)),
                            )
                            .truncate(),
                        );
                    });
                });
            });
        })
        .response
        .interact(egui::Sense::click());

    if row_res.clicked() {
        state.auto_location = false;
        state.selected_location = loc.code.clone();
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
