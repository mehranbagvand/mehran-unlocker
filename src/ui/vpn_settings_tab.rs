use eframe::egui::{self, Color32, RichText, Stroke};

use crate::i18n::{title_font, tr, translate_log, with_rtl_layout, Lang};
use crate::ui::AppState;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    with_rtl_layout(ui, lang, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(err) = &state.last_error {
                egui::Frame::group(&egui::Style::default())
                    .fill(Color32::from_rgb(60, 22, 26))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(248, 113, 113)))
                    .corner_radius(10.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(err)
                                .size(12.5)
                                .color(Color32::from_rgb(254, 202, 202)),
                        );
                    });
                ui.add_space(8.0);
            }
            let has_account = state.has_account();
            if !has_account {
                render_accounts_card(ui, state, lang);
                ui.add_space(12.0);
            }
            render_network_settings_card(ui, state, lang);
            ui.add_space(12.0);
            render_dns_card(ui, state, lang);
            ui.add_space(12.0);
            render_warp_card(ui, state, lang);
            ui.add_space(12.0);
            render_routing_card(ui, state, lang);
            ui.add_space(12.0);
            if has_account {
                render_accounts_card(ui, state, lang);
                ui.add_space(12.0);
            }
            render_tun_programs_card(ui, state, lang);
            ui.add_space(12.0);
            render_logs_card(ui, state, lang);
        });
    });
}

fn card_frame() -> egui::Frame {
    egui::Frame::group(&egui::Style::default())
        .fill(Color32::from_rgb(20, 26, 36))
        .stroke(Stroke::NONE)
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
                    .size(17.5)
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            if ui.button(tr(lang, "btn_refresh")).clicked() {
                state.refresh_vpn_all();
            }
            if ui.button(tr(lang, "btn_restart_proxy")).clicked() {
                state.restart_proxy();
            }
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(tr(lang, "listen_addr")).on_hover_text(tr(lang, "tip_listen"));
            ui.text_edit_singleline(&mut state.vpn_cfg_edit.proxy_listen)
                .on_hover_text(tr(lang, "tip_listen"));
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "proxy_user_lbl"));
            ui.text_edit_singleline(&mut state.vpn_cfg_edit.proxy_username);
            ui.label(tr(lang, "proxy_pass_lbl"));
            ui.add(egui::TextEdit::singleline(&mut state.vpn_cfg_edit.proxy_password).password(true));
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "custom_server_lbl"));
            ui.text_edit_singleline(&mut state.vpn_cfg_edit.proxy_server);
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "transport_label"))
                .on_hover_text(tr(lang, "tip_transport"));
            egui::ComboBox::from_id_salt("transport_combo")
                .selected_text(&state.vpn_cfg_edit.transport)
                .show_ui(ui, |ui| {
                    for t in ["h2", "h3", "auto"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.transport, t.to_string(), t);
                    }
                })
                .response
                .on_hover_text(tr(lang, "tip_transport"));
            ui.label(tr(lang, "ip_ver_label"))
                .on_hover_text(tr(lang, "tip_ip_ver"));
            egui::ComboBox::from_id_salt("ipver_combo")
                .selected_text(&state.vpn_cfg_edit.ip_version)
                .show_ui(ui, |ui| {
                    for v in ["auto", "ipv4", "ipv6"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.ip_version, v.to_string(), v);
                    }
                })
                .response
                .on_hover_text(tr(lang, "tip_ip_ver"));
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "upstream_conns_lbl"));
            ui.add(egui::TextEdit::singleline(&mut state.vpn_cfg_edit.upstream_connections).desired_width(60.0));
            ui.label(tr(lang, "max_conns_lbl"));
            ui.add(egui::TextEdit::singleline(&mut state.vpn_cfg_edit.max_connections).desired_width(70.0));
            ui.label(tr(lang, "idle_sleep_lbl"));
            ui.add(egui::TextEdit::singleline(&mut state.vpn_cfg_edit.idle_sleep).desired_width(80.0));
        });

        ui.add_space(6.0);
        ui.checkbox(&mut state.vpn_cfg_edit.api_relay_enabled, tr(lang, "api_relay_lbl"))
            .on_hover_text(tr(lang, "tip_api_relay"));
        if state.vpn_cfg_edit.api_relay_enabled {
            ui.horizontal(|ui| {
                ui.label(tr(lang, "api_relay_url_lbl"));
                ui.text_edit_singleline(&mut state.vpn_cfg_edit.api_relay);
                if ui.button(tr(lang, "btn_test_relay")).clicked() {
                    state.test_relay();
                }
            });
        }
        ui.checkbox(&mut state.vpn_cfg_edit.shared_relay_enabled, tr(lang, "shared_relay_lbl"))
            .on_hover_text(tr(lang, "tip_api_relay"));

        ui.horizontal(|ui| {
            ui.label(tr(lang, "ech_lbl")).on_hover_text(tr(lang, "tip_ech"));
            egui::ComboBox::from_id_salt("ech_combo")
                .selected_text(&state.vpn_cfg_edit.api_relay_ech)
                .show_ui(ui, |ui| {
                    for v in ["on", "auto", "off"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.api_relay_ech, v.to_string(), v);
                    }
                })
                .response
                .on_hover_text(tr(lang, "tip_ech"));
            ui.label(tr(lang, "hello_split_lbl"))
                .on_hover_text(tr(lang, "tip_hello_split"));
            egui::ComboBox::from_id_salt("hello_combo")
                .selected_text(&state.vpn_cfg_edit.hello_split)
                .show_ui(ui, |ui| {
                    for v in ["auto", "on", "off"] {
                        ui.selectable_value(&mut state.vpn_cfg_edit.hello_split, v.to_string(), v);
                    }
                })
                .response
                .on_hover_text(tr(lang, "tip_hello_split"));
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "ech_cfg_lbl"));
            ui.text_edit_singleline(&mut state.vpn_cfg_edit.api_relay_ech_config);
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, "guardian_lbl"));
            ui.text_edit_singleline(&mut state.vpn_cfg_edit.guardian_endpoint);
        });

        ui.checkbox(&mut state.vpn_cfg_edit.warp_enabled, tr(lang, "warp_enabled_lbl"))
            .on_hover_text(tr(lang, "tip_warp"));
        ui.checkbox(&mut state.vpn_cfg_edit.upstream_proxy_enabled, tr(lang, "upstream_proxy_lbl"))
            .on_hover_text(tr(lang, "tip_upstream"));
        if state.vpn_cfg_edit.upstream_proxy_enabled {
            ui.horizontal(|ui| {
                ui.label("URL:");
                ui.text_edit_singleline(&mut state.vpn_cfg_edit.upstream_proxy);
                if ui.button(tr(lang, "btn_test_upstream")).clicked() {
                    state.test_upstream_proxy();
                }
            });
            ui.horizontal(|ui| {
                ui.label(tr(lang, "proxy_user_lbl"));
                ui.text_edit_singleline(&mut state.vpn_cfg_edit.upstream_proxy_username);
                ui.label(tr(lang, "proxy_pass_lbl"));
                ui.add(egui::TextEdit::singleline(&mut state.vpn_cfg_edit.upstream_proxy_password).password(true));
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
        if let Some(msg) = &state.diagnostic_msg {
            ui.label(RichText::new(msg).size(12.0).color(Color32::from_rgb(110, 231, 183)));
        }
    });
}

fn render_dns_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "dns_title"))
                .family(title_font())
                .size(17.5)
                .color(Color32::from_rgb(226, 232, 240)),
        )
        .on_hover_text(tr(lang, "tip_dns"));
        ui.add_space(6.0);
        ui.label(tr(lang, "dns_servers_lbl"));
        ui.add(
            egui::TextEdit::multiline(&mut state.vpn_cfg_edit.dns_servers)
                .desired_rows(2)
                .desired_width(ui.available_width()),
        )
        .on_hover_text(tr(lang, "tip_dns"));
        ui.checkbox(&mut state.vpn_cfg_edit.dns_fallback, tr(lang, "dns_fallback_lbl"));
        ui.horizontal(|ui| {
            if ui.button(tr(lang, "btn_save")).clicked() {
                state.save_vpn_settings();
            }
            if ui.button(tr(lang, "btn_test_dns")).clicked() {
                state.test_dns();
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
                .size(17.5)
                .color(Color32::from_rgb(226, 232, 240)),
        )
        .on_hover_text(tr(lang, "tip_warp"));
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
                .size(17.5)
                .color(Color32::from_rgb(226, 232, 240)),
        )
        .on_hover_text(tr(lang, "tip_routing"));
        ui.add_space(6.0);
        ui.checkbox(&mut state.vpn_cfg_edit.routing_enabled, tr(lang, "routing_enabled_lbl"))
            .on_hover_text(tr(lang, "tip_routing"));
        ui.horizontal(|ui| {
            ui.label(tr(lang, "routing_region_lbl"));
            ui.add(egui::TextEdit::singleline(&mut state.vpn_cfg_edit.routing_region).desired_width(80.0));
        });
        ui.label(tr(lang, "routing_direct_lbl"));
        ui.add(
            egui::TextEdit::singleline(&mut state.vpn_cfg_edit.routing_direct)
                .desired_width(ui.available_width()),
        );
        ui.label(tr(lang, "routing_block_lbl"));
        ui.add(
            egui::TextEdit::singleline(&mut state.vpn_cfg_edit.routing_block)
                .desired_width(ui.available_width()),
        );
        ui.label(tr(lang, "routing_proxy_lbl"));
        ui.add(
            egui::TextEdit::singleline(&mut state.vpn_cfg_edit.routing_proxy)
                .desired_width(ui.available_width()),
        );

        ui.horizontal(|ui| {
            if ui.button(tr(lang, "btn_save")).clicked() {
                state.save_vpn_settings();
            }
            if ui.button(tr(lang, "btn_update_routing")).clicked() {
                state.update_routing();
            }
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr(lang, "routing_test_lbl"));
            ui.text_edit_singleline(&mut state.routing_test_target);
            if ui.button(tr(lang, "btn_test_routing")).clicked() {
                state.test_routing();
            }
        });
        if let Some(res) = &state.routing_test_result {
            ui.label(RichText::new(res).size(12.0).color(Color32::from_rgb(96, 165, 250)));
        }
    });
}

fn render_accounts_card(ui: &mut egui::Ui, state: &mut AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "accounts_title"))
                .family(title_font())
                .size(17.5)
                .color(Color32::from_rgb(226, 232, 240)),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr(lang, "switch_threshold_lbl"));
            ui.add(egui::TextEdit::singleline(&mut state.vpn_cfg_edit.switch_threshold_percent).desired_width(60.0));
            if ui.button(tr(lang, "btn_save")).clicked() {
                state.save_vpn_settings();
            }
        });
        ui.add_space(6.0);
        if let Some(acc) = &state.accounts_info {
            let items = acc.accounts.clone();
            let count = items.len();
            for (i, a) in items.iter().enumerate() {
                egui::Frame::new()
                    .fill(Color32::from_rgb(24, 32, 46))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let mut en = a.enabled;
                            if ui.checkbox(&mut en, "").changed() {
                                state.toggle_account_enabled(&a.id, en);
                            }
                            let badge = if a.active { "● " } else { "○ " };
                            let col = if a.active {
                                Color32::from_rgb(52, 211, 153)
                            } else {
                                Color32::from_rgb(148, 163, 184)
                            };
                            ui.label(RichText::new(format!("{badge}{}", a.email)).color(col).strong());
                            if let Some(status) = a.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                                ui.label(
                                    RichText::new(format!("[{status}]"))
                                        .size(11.5)
                                        .color(Color32::from_rgb(148, 163, 184)),
                                );
                            }
                            if a.quota_unlimited == Some(true) {
                                ui.label(
                                    RichText::new("∞")
                                        .size(12.5)
                                        .strong()
                                        .color(Color32::from_rgb(56, 189, 248)),
                                )
                                .on_hover_text("Unlimited");
                            }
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
                                ui.add_enabled_ui(i + 1 < count, |ui| {
                                    if ui.small_button("▼").clicked() {
                                        let mut new_ids: Vec<String> = items.iter().map(|x| x.id.clone()).collect();
                                        new_ids.swap(i, i + 1);
                                        state.reorder_accounts(new_ids);
                                    }
                                });
                                ui.add_enabled_ui(i > 0, |ui| {
                                    if ui.small_button("▲").clicked() {
                                        let mut new_ids: Vec<String> = items.iter().map(|x| x.id.clone()).collect();
                                        new_ids.swap(i, i - 1);
                                        state.reorder_accounts(new_ids);
                                    }
                                });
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
            ui.add_enabled(
                state.signin_session_id.is_none() && !state.signin_busy,
                egui::TextEdit::singleline(&mut state.signin_email),
            );
        });

        if state.signin_session_id.is_none() {
            ui.horizontal(|ui| {
                ui.label(tr(lang, "password_lbl"));
                ui.add_enabled(
                    !state.signin_busy,
                    egui::TextEdit::singleline(&mut state.signin_password).password(true),
                );
            });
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
        } else {
            let step = state.signin_step.as_deref().unwrap_or("working");
            if step == "working" {
                ui.horizontal(|ui| {
                    ui.spinner();
                    if ui.button(tr(lang, "btn_cancel")).clicked() {
                        state.cancel_signin();
                    }
                });
            } else if step == "need_email_link" {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!state.signin_busy, |ui| {
                        if ui.button(tr(lang, "btn_opened_link")).clicked() {
                            state.submit_signin_step_value("continue".to_string());
                        }
                    });
                    if ui.button(tr(lang, "btn_cancel")).clicked() {
                        state.cancel_signin();
                    }
                });
            } else {
                if step == "need_captcha" {
                    if state.signin_captcha_texture.is_none() {
                        if let Some(bytes) = &state.signin_captcha_bytes {
                            if let Ok(img) = image::load_from_memory(bytes) {
                                let rgba = img.to_rgba8();
                                let size = [rgba.width() as usize, rgba.height() as usize];
                                let color_img = egui::ColorImage::from_rgba_unmultiplied(
                                    size,
                                    rgba.as_raw(),
                                );
                                let tex = ui.ctx().load_texture(
                                    format!("signin_captcha_{}", state.signin_captcha_seq),
                                    color_img,
                                    egui::TextureOptions::LINEAR,
                                );
                                state.signin_captcha_texture = Some(tex);
                            }
                        }
                    }
                    if let Some(tex) = &state.signin_captcha_texture {
                        ui.add_space(4.0);
                        egui::Frame::new()
                            .fill(Color32::WHITE)
                            .corner_radius(8.0)
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Image::from_texture(tex)
                                        .max_width(280.0),
                                );
                            });
                        ui.add_space(4.0);
                    } else if let (Some(uri), Some(bytes)) =
                        (&state.signin_captcha_uri, &state.signin_captcha_bytes)
                    {
                        ui.add_space(4.0);
                        egui::Frame::new()
                            .fill(Color32::WHITE)
                            .corner_radius(8.0)
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Image::from_bytes(uri.clone(), bytes.clone())
                                        .max_width(280.0),
                                );
                            });
                        ui.add_space(4.0);
                    }
                }
                let lbl_key = match step {
                    "need_email_code" => "signin_step_need_email_code",
                    "need_totp" => "signin_step_need_totp",
                    "need_unblock_code" => "signin_step_need_unblock_code",
                    "need_captcha" => "signin_step_need_captcha",
                    _ => "code_lbl",
                };
                ui.horizontal(|ui| {
                    ui.label(tr(lang, lbl_key));
                    let code_resp = ui.add(
                        egui::TextEdit::singleline(&mut state.signin_code)
                            .desired_width(200.0),
                    );
                    let enter_pressed = code_resp.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.add_enabled_ui(!state.signin_busy, |ui| {
                        if ui.button(tr(lang, "btn_submit_code")).clicked() || enter_pressed {
                            state.submit_signin_code();
                        }
                    });
                    if ui.button(tr(lang, "btn_cancel")).clicked() {
                        state.cancel_signin();
                    }
                });
            }
        }

        if let Some(err) = &state.signin_error {
            ui.add_space(4.0);
            ui.label(RichText::new(err).size(12.0).color(Color32::from_rgb(248, 113, 113)));
        }
        if let Some(msg) = &state.signin_message {
            ui.add_space(4.0);
            ui.label(RichText::new(msg).size(12.0).color(Color32::from_rgb(110, 231, 183)));
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(tr(lang, "btn_export_backup")).clicked() {
                state.export_backup();
            }
            if ui.button(tr(lang, "btn_import_backup")).clicked() {
                state.import_backup();
            }
        });
        if !state.backup_json_text.is_empty() {
            ui.add(
                egui::TextEdit::multiline(&mut state.backup_json_text)
                    .desired_rows(3)
                    .desired_width(ui.available_width()),
            );
        }
    });
}

fn render_tun_programs_card(ui: &mut egui::Ui, state: &AppState, lang: Lang) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr(lang, "tun_title"))
                .family(title_font())
                .size(17.5)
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
                    .size(17.5)
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            if ui.button(tr(lang, "btn_test_dns")).clicked() {
                state.test_dns();
            }
            if ui.button(tr(lang, "btn_refresh_conns")).clicked() {
                state.refresh_connections();
            }
        });
        if ui
            .checkbox(&mut state.vpn_cfg_edit.verbose_logging, tr(lang, "verbose_log_lbl"))
            .changed()
        {
            state.save_vpn_settings();
        }
        if let Some(conns) = &state.active_connections_text {
            egui::ScrollArea::vertical()
                .id_salt("active_conns_scroll")
                .max_height(90.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(conns)
                            .monospace()
                            .size(11.0)
                            .color(Color32::from_rgb(96, 165, 250)),
                    );
                });
        }
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("vpn_logs_scroll")
            .max_height(150.0)
            .show(ui, |ui| {
                for line in state.vpn_logs.iter().rev().take(40).rev() {
                    let translated = translate_log(lang, line);
                    ui.label(
                        RichText::new(translated)
                            .size(12.0)
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                }
            });
    });
}
