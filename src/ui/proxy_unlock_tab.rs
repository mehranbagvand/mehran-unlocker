use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use crate::i18n::{title_font, tr, with_rtl_layout, Lang};
use crate::orchestrator::{ConnectParams, NetworkMode};
use crate::ui::{ActiveTab, AppState};

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        render_hero_screen(ui, state, lang);
    });
}

pub fn render_servers_tab(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        render_locations_page(ui, state, lang);
    });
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

fn render_hero_screen(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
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
    let has_account = state.has_account();
    let can_toggle_power = !busy && (vpn_up || has_account);

    let connected_cc = resolve_connected_cc(state);
    let loc_display = resolve_location_display(state, &connected_cc, lang);
    let loc_ping = resolve_location_ping(state, &connected_cc);
    let quota_text = format_account_quota(state, lang);

    egui::ScrollArea::vertical().show(ui, |ui| {
        let canvas_clip = ui.max_rect();
        ui.add_space(10.0);

        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 12.0);

            // Power Orb inspired by ArmanVPN
            let size = egui::vec2(156.0, 156.0);
            let power_sense = if can_toggle_power {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            };
            let (rect, response) = ui.allocate_exact_size(size, power_sense);
            let hovered = response.hovered() && can_toggle_power;

            let (orb_fill, icon_col, ring_rgb) = if vpn_up {
                (
                    Color32::from_rgb(62, 232, 181),
                    Color32::WHITE,
                    Color32::from_rgb(62, 232, 181),
                )
            } else if busy {
                (
                    Color32::from_rgb(56, 132, 214),
                    Color32::WHITE,
                    Color32::from_rgb(96, 165, 250),
                )
            } else if !has_account {
                (
                    Color32::from_rgb(54, 59, 68),
                    Color32::from_rgb(120, 128, 142),
                    Color32::from_rgb(82, 88, 99),
                )
            } else {
                (
                    if hovered {
                        Color32::from_rgb(104, 110, 122)
                    } else {
                        Color32::from_rgb(82, 88, 99)
                    },
                    Color32::from_rgb(228, 232, 240),
                    Color32::from_rgb(132, 138, 150),
                )
            };

            let painter = ui.painter().with_clip_rect(canvas_clip);
            let center = rect.center();

            for (r, alpha) in [
                (82.0, if vpn_up { 85u8 } else { 42 }),
                (108.0, if vpn_up { 50 } else { 28 }),
                (138.0, if vpn_up { 30 } else { 18 }),
                (172.0, if vpn_up { 18 } else { 11 }),
                (210.0, if vpn_up { 10 } else { 6 }),
            ] {
                painter.circle_stroke(
                    center,
                    r,
                    Stroke::new(
                        1.1,
                        Color32::from_rgba_unmultiplied(
                            ring_rgb.r(),
                            ring_rgb.g(),
                            ring_rgb.b(),
                            alpha,
                        ),
                    ),
                );
            }

            if vpn_up || busy {
                painter.circle_filled(
                    center,
                    70.0,
                    Color32::from_rgba_unmultiplied(
                        ring_rgb.r(),
                        ring_rgb.g(),
                        ring_rgb.b(),
                        if hovered { 48 } else { 28 },
                    ),
                );
            }
            painter.circle_filled(center, 60.0, orb_fill);

            let icon_rect = egui::Rect::from_center_size(center, egui::vec2(46.0, 46.0));
            let power_img = egui::Image::from_bytes(
                "bytes://hero_power.svg",
                include_bytes!("../../assets/icons/power.svg"),
            )
            .tint(icon_col)
            .fit_to_exact_size(egui::vec2(46.0, 46.0))
            .sense(power_sense);
            let icon_resp = ui
                .new_child(egui::UiBuilder::new().max_rect(icon_rect))
                .add(power_img);

            if (response.clicked() || icon_resp.clicked()) && can_toggle_power {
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
            let caption_col = if vpn_up {
                Color32::from_rgb(62, 232, 181)
            } else {
                Color32::WHITE
            };
            let ping_label: Option<(String, Color32)> = if vpn_up {
                if let Some(ms) = state.live_ping_ms.or(loc_ping) {
                    let col = if ms < 120 {
                        Color32::from_rgb(62, 232, 181)
                    } else if ms < 250 {
                        Color32::from_rgb(251, 191, 36)
                    } else {
                        Color32::from_rgb(248, 113, 113)
                    };
                    Some((format!("{ms} ms"), col))
                } else {
                    state
                        .vpn_status
                        .as_ref()
                        .and_then(|s| s.warp.as_ref())
                        .map(|w| w.latency.trim())
                        .filter(|s| !s.is_empty())
                        .map(|s| (s.to_string(), Color32::from_rgb(62, 232, 181)))
                }
            } else {
                None
            };
            let mut reping_clicked = false;
            centered_row(ui, "hero_caption_row", |ui| {
                ui.label(
                    RichText::new(orb_caption)
                        .family(title_font())
                        .size(26.0)
                        .color(caption_col),
                );
                if vpn_up {
                    if let Some((ping_txt, ping_col)) = ping_label {
                        ui.add_space(10.0);
                        if state.live_pinging {
                            ui.spinner();
                            ui.label(
                                RichText::new(tr(lang, "pinging"))
                                    .size(11.5)
                                    .color(Color32::from_rgb(96, 165, 250)),
                            );
                        } else {
                            let ping_btn = egui::Button::new(
                                RichText::new(format!("Ping {ping_txt}"))
                                    .size(11.5)
                                    .strong()
                                    .color(ping_col),
                            )
                            .fill(Color32::from_rgb(22, 32, 46))
                            .stroke(Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(
                                    ping_col.r(),
                                    ping_col.g(),
                                    ping_col.b(),
                                    70,
                                ),
                            ))
                            .corner_radius(12.0);
                            if ui
                                .add(ping_btn)
                                .on_hover_text(tr(lang, "ping_servers"))
                                .clicked()
                            {
                                reping_clicked = true;
                            }
                        }
                    }
                }
            });
            if reping_clicked {
                state.trigger_live_ping();
            }

            if vpn_up {
                let ip_val = state
                    .vpn_status
                    .as_ref()
                    .and_then(|s| s.exit.as_ref())
                    .map(|e| e.ipv4.as_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("-");
                let proxy_val = state
                    .vpn_status
                    .as_ref()
                    .map(|s| s.proxy_addr())
                    .unwrap_or_else(|| crate::vpn_process::VPN_PROXY_ADDR.to_string());
                let traffic = session_traffic_values(state);
                let muted = Color32::from_rgb(148, 163, 184);
                centered_row(ui, "hero_conn_info", |ui| {
                    ui.label(
                        RichText::new(format!("{ip_val}  •  {proxy_val}"))
                            .size(12.5)
                            .color(muted),
                    );
                    if let Some((down, up)) = traffic {
                        ui.label(RichText::new("  •  ").size(12.5).color(muted));
                        ui.add(
                            egui::Image::from_bytes(
                                "bytes://hero_arrow_down.svg",
                                include_bytes!("../../assets/icons/arrow_down.svg"),
                            )
                            .tint(Color32::from_rgb(62, 232, 181))
                            .fit_to_exact_size(egui::vec2(13.0, 13.0)),
                        );
                        ui.label(RichText::new(fmt_bytes(down)).size(12.5).color(muted));
                        ui.add_space(6.0);
                        ui.add(
                            egui::Image::from_bytes(
                                "bytes://hero_arrow_up.svg",
                                include_bytes!("../../assets/icons/arrow_up.svg"),
                            )
                            .tint(Color32::from_rgb(96, 165, 250))
                            .fit_to_exact_size(egui::vec2(13.0, 13.0)),
                        );
                        ui.label(RichText::new(fmt_bytes(up)).size(12.5).color(muted));
                    }
                });
            } else {
                let (hint_key, hint_col) = if has_account {
                    ("click_to_connect", Color32::from_rgb(148, 163, 184))
                } else {
                    ("add_email_first", Color32::from_rgb(251, 191, 36))
                };
                ui.label(
                    RichText::new(tr(lang, hint_key))
                        .size(12.5)
                        .color(hint_col),
                );
            }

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

            ui.add_space(4.0);

            // Segmented Network Mode Pill Bar (matches reference screenshot)
            let mut clicked_mode: Option<NetworkMode> = None;
            ui.add_enabled_ui(has_account, |ui| {
                centered_row(ui, "hero_mode_bar", |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(24, 30, 46))
                        .corner_radius(24.0)
                        .inner_margin(egui::Margin::symmetric(6, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if mode_segment(
                                    ui,
                                    state.network_mode,
                                    NetworkMode::Tun,
                                    tr(lang, "mode_tun"),
                                ) {
                                    clicked_mode = Some(NetworkMode::Tun);
                                }
                                if mode_segment(
                                    ui,
                                    state.network_mode,
                                    NetworkMode::SystemProxy,
                                    tr(lang, "mode_sys_proxy"),
                                ) {
                                    clicked_mode = Some(NetworkMode::SystemProxy);
                                }
                                if mode_segment(
                                    ui,
                                    state.network_mode,
                                    NetworkMode::LocalProxyOnly,
                                    tr(lang, "mode_local"),
                                ) {
                                    clicked_mode = Some(NetworkMode::LocalProxyOnly);
                                }
                            });
                        });
                });
            });
            if let Some(mode) = clicked_mode {
                let unsupported_err = match mode {
                    NetworkMode::Tun
                        if state.vpn_status.as_ref().is_some_and(|s| !s.tun_supported) =>
                    {
                        Some(tr(lang, "err_tun_unsupported"))
                    }
                    NetworkMode::SystemProxy
                        if state
                            .vpn_status
                            .as_ref()
                            .is_some_and(|s| !s.system_proxy_supported) =>
                    {
                        Some(tr(lang, "err_sys_proxy_unsupported"))
                    }
                    _ => None,
                };
                if let Some(err) = unsupported_err {
                    state.last_error = Some(err.to_string());
                } else if vpn_up && !busy && has_account {
                    state.start_switch_mode(mode);
                } else if !vpn_up {
                    state.network_mode = mode;
                }
            }

            let mode_desc = match state.network_mode {
                NetworkMode::SystemProxy => tr(lang, "mode_sys_proxy_desc"),
                NetworkMode::Tun => tr(lang, "mode_tun_desc"),
                NetworkMode::LocalProxyOnly => tr(lang, "mode_local_desc"),
            };
            ui.label(
                RichText::new(mode_desc)
                    .size(12.0)
                    .color(Color32::from_rgb(132, 146, 174)),
            );

            ui.add_space(10.0);

            // Two Side-by-Side Rounded Cards: Location Picker & Account Quota
            let card_w = ui.available_width().min(720.0);
            ui.allocate_ui_with_layout(
                egui::vec2(card_w, 0.0),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.columns(2, |cols| {
                        if rtl {
                            render_quota_card(&mut cols[0], state, &quota_text, lang, rtl);
                            cols[1].add_enabled_ui(has_account, |ui| {
                                render_location_picker_card(
                                    ui,
                                    state,
                                    &connected_cc,
                                    &loc_display,
                                    loc_ping,
                                    lang,
                                    rtl,
                                );
                            });
                        } else {
                            cols[0].add_enabled_ui(has_account, |ui| {
                                render_location_picker_card(
                                    ui,
                                    state,
                                    &connected_cc,
                                    &loc_display,
                                    loc_ping,
                                    lang,
                                    rtl,
                                );
                            });
                            render_quota_card(&mut cols[1], state, &quota_text, lang, rtl);
                        }
                    });
                },
            );

            ui.add_space(6.0);

            // Subtle Unlocker Toggles + Badge
            centered_row(ui, "hero_unlocker_strip", |ui| {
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
                ui.add_space(6.0);
                let (bypass_key, bypass_bg, bypass_fg) = if state.vpn_cfg_edit.routing_enabled {
                    (
                        "iran_bypass_active",
                        Color32::from_rgb(18, 64, 82),
                        Color32::from_rgb(103, 232, 249),
                    )
                } else {
                    (
                        "iran_bypass_inactive",
                        Color32::from_rgb(51, 58, 72),
                        Color32::from_rgb(148, 163, 184),
                    )
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(tr(lang, bypass_key)).size(11.5).strong().color(bypass_fg))
                            .fill(bypass_bg)
                            .stroke(Stroke::NONE)
                            .corner_radius(20.0),
                    )
                    .clicked()
                {
                    state.tab = ActiveTab::VpnSettings;
                }
                ui.add_space(8.0);
                ui.add_enabled_ui(has_account, |ui| {
                    ui.checkbox(
                        &mut state.enable_unlocker_proxy,
                        RichText::new(tr(lang, "opt_bind_proxy"))
                            .size(11.5)
                            .color(Color32::from_rgb(160, 174, 192)),
                    );
                    ui.add_space(8.0);
                    ui.checkbox(
                        &mut state.enable_sign_in_unlock,
                        RichText::new(tr(lang, "opt_signin_unlock"))
                            .size(11.5)
                            .color(Color32::from_rgb(160, 174, 192)),
                    );
                });
            });

            if let Some(err) = &state.last_error {
                ui.label(RichText::new(err).size(12.0).color(Color32::from_rgb(248, 113, 113)));
            }
        });
    });
}

fn mode_segment(
    ui: &mut egui::Ui,
    current: NetworkMode,
    target: NetworkMode,
    label: &str,
) -> bool {
    let selected = current == target;
    let fill = if selected {
        Color32::from_rgb(59, 66, 107)
    } else {
        Color32::TRANSPARENT
    };
    let text_col = if selected {
        Color32::WHITE
    } else {
        Color32::from_rgb(168, 178, 209)
    };
    let btn = egui::Button::new(RichText::new(label).size(12.5).strong().color(text_col))
        .fill(fill)
        .stroke(Stroke::NONE)
        .corner_radius(20.0)
        .min_size(egui::vec2(104.0, 32.0));
    ui.add(btn).clicked() && !selected
}

fn render_location_picker_card(
    ui: &mut egui::Ui,
    state: &mut AppState,
    cc: &str,
    loc_display: &str,
    loc_ping: Option<i64>,
    lang: Lang,
    rtl: bool,
) {
    let mut ping_clicked = false;
    let card_resp = egui::Frame::new()
        .fill(Color32::from_rgb(22, 27, 43))
        .corner_radius(18.0)
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if rtl {
                    ui.label(
                        RichText::new("<")
                            .size(16.0)
                            .strong()
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    if state.pinging {
                        ui.spinner();
                    } else if let Some(ms) = loc_ping {
                        let pcol = ping_color(ms);
                        let pbtn = egui::Button::new(
                            RichText::new(format!("{ms} ms")).size(11.5).strong().color(pcol),
                        )
                        .fill(Color32::from_rgb(28, 35, 56))
                        .stroke(Stroke::NONE)
                        .corner_radius(10.0);
                        if ui.add(pbtn).clicked() {
                            ping_clicked = true;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        state.flags.show(ui, cc, egui::vec2(32.0, 22.0));
                        ui.add_space(8.0);
                        ui.with_layout(Layout::top_down(Align::RIGHT), |ui| {
                            ui.label(
                                RichText::new(tr(lang, "loc_card_lbl"))
                                    .size(11.0)
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(loc_display)
                                        .size(14.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .truncate(),
                            );
                        });
                    });
                } else {
                    state.flags.show(ui, cc, egui::vec2(32.0, 22.0));
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(tr(lang, "loc_card_lbl"))
                                .size(11.0)
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(loc_display)
                                    .size(14.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .truncate(),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(">")
                                .size(16.0)
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        if state.pinging {
                            ui.spinner();
                        } else if let Some(ms) = loc_ping {
                            let pcol = ping_color(ms);
                            let pbtn = egui::Button::new(
                                RichText::new(format!("{ms} ms")).size(11.5).strong().color(pcol),
                            )
                            .fill(Color32::from_rgb(28, 35, 56))
                            .stroke(Stroke::NONE)
                            .corner_radius(10.0);
                            if ui.add(pbtn).clicked() {
                                ping_clicked = true;
                            }
                        }
                    });
                }
            });
        })
        .response
        .interact(egui::Sense::click());

    if ping_clicked {
        state.trigger_ping_locations();
    } else if card_resp.clicked() {
        state.tab = ActiveTab::Servers;
    }
}

fn render_quota_card(
    ui: &mut egui::Ui,
    state: &mut AppState,
    quota_text: &str,
    lang: Lang,
    rtl: bool,
) {
    let has_account = state.has_account();
    let card_stroke = if has_account {
        Stroke::NONE
    } else {
        Stroke::new(1.2, Color32::from_rgb(251, 191, 36))
    };
    let quota_val_col = if has_account {
        Color32::WHITE
    } else {
        Color32::from_rgb(251, 191, 36)
    };
    let card_resp = egui::Frame::new()
        .fill(Color32::from_rgb(22, 27, 43))
        .stroke(card_stroke)
        .corner_radius(18.0)
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let draw_badge = |ui: &mut egui::Ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.circle_stroke(
                        r.center(),
                        15.0,
                        Stroke::new(2.2, Color32::from_rgb(148, 163, 240)),
                    );
                    p.text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        "∞",
                        egui::FontId::proportional(17.0),
                        Color32::from_rgb(186, 198, 255),
                    );
                };

                if rtl {
                    ui.label(
                        RichText::new("<")
                            .size(16.0)
                            .strong()
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        draw_badge(ui);
                        ui.add_space(8.0);
                        ui.with_layout(Layout::top_down(Align::RIGHT), |ui| {
                            ui.label(
                                RichText::new(tr(lang, "quota_card_lbl"))
                                    .size(11.0)
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                            ui.label(
                                RichText::new(quota_text)
                                    .size(14.0)
                                    .strong()
                                    .color(quota_val_col),
                            );
                        });
                    });
                } else {
                    draw_badge(ui);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(tr(lang, "quota_card_lbl"))
                                .size(11.0)
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.label(
                            RichText::new(quota_text)
                                .size(14.0)
                                .strong()
                                .color(quota_val_col),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(">")
                                .size(16.0)
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
                }
            });
        })
        .response
        .interact(egui::Sense::click());

    if card_resp.clicked() {
        state.tab = ActiveTab::VpnSettings;
    }
}

fn render_locations_page(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    let rtl = lang.is_rtl();
    let vpn_up = state
        .vpn_status
        .as_ref()
        .map(|s| s.is_running())
        .unwrap_or(false);

    egui::Frame::new()
        .fill(Color32::from_rgb(18, 24, 34))
        .corner_radius(16.0)
        .inner_margin(20.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            rtl_row(ui, rtl, |ui| {
                ui.label(
                    RichText::new(tr(lang, "location_title"))
                        .family(title_font())
                        .size(18.5)
                        .color(Color32::from_rgb(241, 245, 249)),
                );
                if !state.locations.is_empty() {
                    ui.add_space(6.0);
                    pill(
                        ui,
                        &format!("{} {}", state.locations.len(), tr(lang, "servers_count")),
                        Color32::from_rgb(28, 38, 54),
                        Color32::from_rgb(148, 163, 184),
                    );
                }
                ui.add_space(10.0);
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
            ui.add_space(12.0);

            ui.columns(2, |cols| {
                let mut auto_checked = state.auto_location;
                let auto_resp = egui::Frame::new()
                    .fill(if state.auto_location {
                        Color32::from_rgb(16, 48, 66)
                    } else {
                        Color32::from_rgb(24, 32, 46)
                    })
                    .corner_radius(10.0)
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(&mut cols[0], |ui| {
                        ui.set_width(ui.available_width());
                        rtl_row(ui, rtl, |ui| {
                            ui.checkbox(&mut auto_checked, tr(lang, "auto_location"))
                        })
                    });
                if auto_resp.inner.changed() {
                    if auto_checked {
                        if vpn_up {
                            state.start_switch_location("REC");
                        } else {
                            state.apply_location_selection("REC");
                        }
                        state.tab = ActiveTab::ProxyUnlock;
                    } else {
                        state.auto_location = false;
                    }
                }

                cols[1].add(
                    egui::TextEdit::singleline(&mut state.location_search)
                        .hint_text(tr(lang, "search_location"))
                        .desired_width(cols[1].available_width())
                        .margin(egui::Margin::symmetric(10, 8)),
                );
            });

            ui.add_space(12.0);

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
            let mut chosen_code: Option<String> = None;

            egui::ScrollArea::vertical()
                .id_salt("locations_page_scroll")
                .max_height(460.0)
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
                                if render_location_row(&mut cols[0], state, &pair[0]) {
                                    chosen_code = Some(pair[0].code.clone());
                                }
                                if let Some(second) = pair.get(1) {
                                    if render_location_row(&mut cols[1], state, second) {
                                        chosen_code = Some(second.code.clone());
                                    }
                                }
                            });
                            ui.add_space(6.0);
                        }
                    } else {
                        for loc in &filtered {
                            if render_location_row(ui, state, loc) {
                                chosen_code = Some(loc.code.clone());
                            }
                            ui.add_space(6.0);
                        }
                    }
                });

            if let Some(code) = chosen_code {
                if vpn_up {
                    state.start_switch_location(&code);
                } else {
                    state.apply_location_selection(&code);
                }
                state.tab = ActiveTab::ProxyUnlock;
            }
        });
}

fn render_location_row(
    ui: &mut egui::Ui,
    state: &mut AppState,
    loc: &crate::vpn_client::LocationItem,
) -> bool {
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
                        ui.label(
                            RichText::new(format!("{ms} ms"))
                                .size(11.5)
                                .strong()
                                .color(ping_color(ms)),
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

    row_res.clicked()
}

fn ping_color(ms: i64) -> Color32 {
    if ms < 160 {
        Color32::from_rgb(52, 211, 153)
    } else if ms < 350 {
        Color32::from_rgb(251, 191, 36)
    } else {
        Color32::from_rgb(248, 113, 113)
    }
}

fn resolve_connected_cc(state: &AppState) -> String {
    if let Some(s) = &state.vpn_status {
        if let Some(ex) = &s.exit {
            if !ex.country_code.is_empty() {
                return ex.country_code.clone();
            }
        }
        if !s.proxy.country_code.is_empty() && s.proxy.country_code != "REC" {
            return s.proxy.country_code.clone();
        }
        if !s.selection.is_empty() && s.selection != "REC" {
            return s.selection.clone();
        }
    }
    if state.auto_location {
        "REC".to_string()
    } else {
        state.selected_location.clone()
    }
}

fn resolve_location_display(state: &AppState, cc: &str, lang: Lang) -> String {
    if let Some(s) = &state.vpn_status {
        let country = s
            .exit
            .as_ref()
            .map(|e| e.country_name.as_str())
            .filter(|x| !x.is_empty())
            .or_else(|| Some(s.proxy.country_name.as_str()).filter(|x| !x.is_empty() && *x != "Recomended Location"))
            .or_else(|| Some(s.selection_name.as_str()).filter(|x| !x.is_empty()));
        let city = s
            .exit
            .as_ref()
            .map(|e| e.city.as_str())
            .filter(|x| !x.is_empty())
            .or_else(|| Some(s.proxy.city_name.as_str()).filter(|x| !x.is_empty() && *x != "Recomended City"));
        if let Some(c) = country {
            return match city {
                Some(ct) if ct != c => format!("{c} — {ct}"),
                _ => c.to_string(),
            };
        }
    }
    if cc == "REC" || state.auto_location {
        return tr(lang, "auto_location").to_string();
    }
    state
        .locations
        .iter()
        .find(|l| l.code == cc)
        .map(|l| l.name.clone())
        .unwrap_or_else(|| cc.to_string())
}

fn resolve_location_ping(state: &AppState, cc: &str) -> Option<i64> {
    if let Some(ms) = state
        .vpn_status
        .as_ref()
        .and_then(|s| s.last_test.as_ref())
        .filter(|t| t.ok)
        .and_then(|t| t.ping_ms())
    {
        return Some(ms);
    }
    state
        .locations
        .iter()
        .find(|l| l.code.eq_ignore_ascii_case(cc))
        .and_then(|l| l.latency())
}

fn format_account_quota(state: &AppState, lang: Lang) -> String {
    if !state.has_account() {
        return tr(lang, "quota_add_email").to_string();
    }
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

fn session_traffic_values(state: &AppState) -> Option<(u64, u64)> {
    let tr = state.vpn_status.as_ref()?.traffic.as_ref()?;
    let up = tr.get("up").and_then(|v| v.as_u64()).unwrap_or(0);
    let down = tr.get("down").and_then(|v| v.as_u64()).unwrap_or(0);
    Some((down, up))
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
