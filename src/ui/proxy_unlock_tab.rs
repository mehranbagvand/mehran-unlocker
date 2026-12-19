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

/// Horizontal row centered to exact pixel width using `ui.horizontal` tight bounds.
fn centered_row(ui: &mut egui::Ui, salt: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    let id = ui.make_persistent_id(salt);
    let prev_w = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
    let avail = ui.available_width();
    let pad = if prev_w > 0.0 && avail > prev_w {
        (avail - prev_w) * 0.5
    } else {
        0.0
    };
    ui.horizontal(|ui| {
        if pad > 0.0 {
            ui.add_space(pad);
        }
        let inner_resp = ui.horizontal(add_contents).response;
        let measured = inner_resp.rect.width();
        if measured > 0.0 {
            ui.data_mut(|d| d.insert_temp(id, measured));
        }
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

fn card_frame(_accent: Option<Color32>) -> egui::Frame {
    egui::Frame::group(&egui::Style::default())
        .fill(Color32::from_rgb(18, 24, 34))
        .stroke(Stroke::NONE)
        .corner_radius(16.0)
        .inner_margin(20.0)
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

    let hero_resp = card_frame(None).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let card_clip = ui.max_rect().expand(20.0);

        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 12.0);

            // Resolve actual connected location (exit -> proxy -> selection)
            let connected_cc = state
                .vpn_status
                .as_ref()
                .map(|s| {
                    if let Some(ex) = &s.exit {
                        if !ex.country_code.is_empty() {
                            return ex.country_code.clone();
                        }
                    }
                    if !s.proxy.country_code.is_empty() {
                        return s.proxy.country_code.clone();
                    }
                    s.selection.clone()
                })
                .unwrap_or_default();

            let quota_text = format_account_quota(state, lang);

            // Top centered status pills: Account Quota + Unlocker + Flag
            centered_row(ui, "hero_top_pills", |ui| {
                pill(
                    ui,
                    &format!("{}: {}", tr(lang, "quota_label"), quota_text),
                    Color32::from_rgb(24, 34, 52),
                    Color32::from_rgb(125, 211, 252),
                );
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
                if !connected_cc.is_empty() {
                    state.flags.show(ui, &connected_cc, egui::vec2(26.0, 18.0));
                }
            });

            // Large Solid Power Orb with Radiating Concentric Ripple Rings
            let size = egui::vec2(148.0, 148.0);
            let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
            let hovered = response.hovered() && !busy;

            let orb_color = if vpn_up {
                Color32::from_rgb(62, 232, 181)
            } else if busy {
                Color32::from_rgb(96, 165, 250)
            } else if hovered {
                Color32::from_rgb(76, 201, 248)
            } else {
                Color32::from_rgb(56, 189, 248)
            };

            let painter = ui.painter().with_clip_rect(card_clip);
            let center = rect.center();

            for (r, alpha) in [
                (72.0, 95u8),
                (94.0, 55),
                (120.0, 32),
                (150.0, 18),
                (184.0, 10),
            ] {
                painter.circle_stroke(
                    center,
                    r,
                    Stroke::new(
                        1.1,
                        Color32::from_rgba_unmultiplied(
                            orb_color.r(),
                            orb_color.g(),
                            orb_color.b(),
                            alpha,
                        ),
                    ),
                );
            }

            painter.circle_filled(
                center,
                66.0,
                Color32::from_rgba_unmultiplied(
                    orb_color.r(),
                    orb_color.g(),
                    orb_color.b(),
                    if hovered { 48 } else { 30 },
                ),
            );
            painter.circle_filled(center, 56.0, orb_color);

            let icon_stroke = Stroke::new(3.6, Color32::WHITE);
            painter.circle_stroke(center + egui::vec2(0.0, 3.0), 15.0, icon_stroke);
            painter.line_segment(
                [center - egui::vec2(0.0, 17.0), center - egui::vec2(0.0, 1.0)],
                icon_stroke,
            );

            if response.clicked() && !busy {
                if !vpn_up {
                    let params = ConnectParams {
                        auto_location: state.auto_location,
                        location_code: state.selected_location.clone(),
                        mode: state.network_mode,
                        enable_unlocker_proxy: state.enable_unlocker_proxy,
                        enable_sign_in_unlock: state.enable_sign_in_unlock,
                        already_patched: state
                            .unlocker_status
                            .as_ref()
                            .is_some_and(|s| s.client_patch.is_on()),
                    };
                    state.start_connect_and_unlock(params);
                } else {
                    state.start_disconnect(false);
                }
            }

            let orb_caption = if busy {
                tr(lang, "btn_connecting")
            } else if vpn_up {
                tr(lang, "orb_connected")
            } else {
                tr(lang, "orb_connect")
            };
            ui.label(
                RichText::new(orb_caption)
                    .family(title_font())
                    .size(22.0)
                    .color(orb_color),
            );

            let loc_val = state
                .vpn_status
                .as_ref()
                .map(|s| {
                    let country = s
                        .exit
                        .as_ref()
                        .map(|e| e.country_name.as_str())
                        .filter(|x| !x.is_empty())
                        .or_else(|| {
                            Some(s.proxy.country_name.as_str()).filter(|x| !x.is_empty())
                        })
                        .or_else(|| Some(s.selection_name.as_str()).filter(|x| !x.is_empty()));
                    let city = s
                        .exit
                        .as_ref()
                        .map(|e| e.city.as_str())
                        .filter(|x| !x.is_empty())
                        .or_else(|| Some(s.proxy.city_name.as_str()).filter(|x| !x.is_empty()));
                    match (country, city) {
                        (Some(c), Some(ct)) if ct != c => format!("{c} — {ct} ({connected_cc})"),
                        (Some(c), _) if !connected_cc.is_empty() => format!("{c} ({connected_cc})"),
                        (Some(c), _) => c.to_string(),
                        _ if !s.selection.is_empty() => s.selection.clone(),
                        _ => "-".to_string(),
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
                .unwrap_or_else(|| crate::vpn_process::VPN_PROXY_ADDR.to_string());
            let net_val = state
                .vpn_status
                .as_ref()
                .and_then(|s| s.exit.as_ref())
                .map(|e| e.network.clone())
                .unwrap_or_default();

            centered_row(ui, "hero_stats_row", |ui| {
                minimal_stat(ui, tr(lang, "proxy_port"), &proxy_val);
                ui.label(RichText::new("•").color(Color32::from_rgb(71, 85, 105)));
                minimal_stat(ui, tr(lang, "exit_ip"), &ip_val);
                ui.label(RichText::new("•").color(Color32::from_rgb(71, 85, 105)));
                minimal_stat(ui, tr(lang, "active_location"), &loc_val);
                if vpn_up && !net_val.is_empty() {
                    ui.label(RichText::new("•").color(Color32::from_rgb(71, 85, 105)));
                    ui.label(
                        RichText::new(&net_val)
                            .size(12.0)
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                }
            });

            if vpn_up {
                if let Some(traffic_str) = format_session_traffic(state) {
                    centered_row(ui, "hero_traffic_row", |ui| {
                        pill(
                            ui,
                            &format!("{}: {}", tr(lang, "traffic_label"), traffic_str),
                            Color32::from_rgb(22, 30, 44),
                            Color32::from_rgb(148, 163, 184),
                        );
                    });
                }
            }

            // Segmented Network Mode Container (borderless pill bar)
            let mut mode_changed = false;
            centered_row(ui, "hero_mode_row", |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(14, 19, 28))
                    .corner_radius(10.0)
                    .inner_margin(4.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            mode_changed |= compact_mode_pill(
                                ui,
                                &mut state.network_mode,
                                NetworkMode::LocalProxyOnly,
                                tr(lang, "mode_local"),
                            );
                            mode_changed |= compact_mode_pill(
                                ui,
                                &mut state.network_mode,
                                NetworkMode::Tun,
                                tr(lang, "mode_tun"),
                            );
                            mode_changed |= compact_mode_pill(
                                ui,
                                &mut state.network_mode,
                                NetworkMode::SystemProxy,
                                tr(lang, "mode_sys_proxy"),
                            );
                        });
                    });
            });
            if mode_changed && vpn_up && !busy {
                state.start_switch_mode(state.network_mode);
            }

            centered_row(ui, "hero_toggles_row", |ui| {
                ui.checkbox(
                    &mut state.enable_unlocker_proxy,
                    RichText::new(tr(lang, "opt_bind_proxy"))
                        .size(12.0)
                        .color(Color32::from_rgb(203, 213, 225)),
                );
                ui.add_space(12.0);
                ui.checkbox(
                    &mut state.enable_sign_in_unlock,
                    RichText::new(tr(lang, "opt_signin_unlock"))
                        .size(12.0)
                        .color(Color32::from_rgb(203, 213, 225)),
                );
            });

            if busy {
                centered_row(ui, "hero_busy_row", |ui| {
                    ui.spinner();
                    if let Some(step) = &state.orchestrator_progress {
                        ui.label(
                            RichText::new(tr(lang, step_key(step)))
                                .size(12.5)
                                .color(Color32::from_rgb(96, 165, 250)),
                        );
                    }
                });
            }

            if let Some(err) = &state.last_error {
                ui.label(RichText::new(err).size(12.0).color(Color32::from_rgb(248, 113, 113)));
            }
        });
    });
    let _ = hero_resp;
}

fn compact_mode_pill(
    ui: &mut egui::Ui,
    current: &mut NetworkMode,
    target: NetworkMode,
    label: &str,
) -> bool {
    let selected = *current == target;
    let fill = if selected {
        Color32::from_rgb(14, 116, 144)
    } else {
        Color32::from_rgb(30, 41, 59)
    };
    let btn = egui::Button::new(RichText::new(label).size(12.0).strong().color(Color32::WHITE))
        .fill(fill)
        .stroke(Stroke::NONE)
        .corner_radius(8.0)
        .min_size(egui::vec2(0.0, 28.0));
    if ui.add(btn).clicked() && !selected {
        *current = target;
        return true;
    }
    false
}

fn minimal_stat(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.label(
        RichText::new(format!("{label}: "))
            .size(12.0)
            .color(Color32::from_rgb(148, 163, 184)),
    );
    ui.label(
        RichText::new(value)
            .size(12.5)
            .strong()
            .color(Color32::from_rgb(241, 245, 249)),
    );
}

fn render_location_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
    card_frame(None).show(ui, |ui| {
        ui.set_width(ui.available_width());
        rtl_row(ui, rtl, |ui| {
            let loc_count = state.locations.len();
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
            ui.add_space(8.0);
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
                .stroke(Stroke::NONE)
                .corner_radius(8.0);
                if ui.add(pbtn).clicked() {
                    state.trigger_ping_locations();
                }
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
                .stroke(Stroke::NONE)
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
    let row_res = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::NONE)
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

fn format_account_quota(state: &AppState, lang: Lang) -> String {
    let Some(st) = &state.vpn_status else {
        return "-".to_string();
    };
    let acc = &st.active_account;
    let unlimited = acc
        .get("usage")
        .and_then(|u| u.get("unlimited"))
        .and_then(|b| b.as_bool())
        .unwrap_or(false);
    if unlimited {
        return tr(lang, "quota_unlimited").to_string();
    }
    if let Some(pct) = acc.get("used_percent").and_then(|v| v.as_u64()) {
        return format!("{pct}%");
    }
    "-".to_string()
}

fn format_session_traffic(state: &AppState) -> Option<String> {
    let tr = state.vpn_status.as_ref()?.traffic.as_ref()?;
    let up = tr.get("up").and_then(|v| v.as_u64()).unwrap_or(0);
    let down = tr.get("down").and_then(|v| v.as_u64()).unwrap_or(0);
    Some(format!("↓ {}  ↑ {}", fmt_bytes(down), fmt_bytes(up)))
}

fn fmt_bytes(b: u64) -> String {
    if b >= 1_073_741_824 {
        format!("{:.2} GB", b as f64 / 1_073_741_824.0)
    } else if b >= 1_048_576 {
        format!("{:.1} MB", b as f64 / 1_048_576.0)
    } else if b >= 1024 {
        format!("{} KB", b / 1024)
    } else {
        format!("{b} B")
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
