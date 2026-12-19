pub mod about_tab;
pub mod classic_unlocker_tab;
pub mod proxy_unlock_tab;
pub mod vpn_settings_tab;

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ag_unlocker::ops::{self, Cmd, Event, Status, Worker};
use ag_unlocker::settings::Settings;
use eframe::egui::{self, Color32, RichText};
use serde_json::Value;

use crate::flags::FlagCache;
use crate::i18n::{title_font, tr, Lang};
use crate::orchestrator::{
    spawn_connect_and_unlock, spawn_disconnect, ConnectParams, NetworkMode, OrchestratorEvent,
};
use crate::vpn_client::{
    AccountsResponse, LocationItem, RoutingInfo, TunProgram, VpnClient, VpnStatus, WarpInfo,
};
use crate::vpn_process::VpnProcess;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    ProxyUnlock,
    VpnSettings,
    ClassicUnlocker,
    About,
}

#[derive(Debug, Clone)]
pub struct VpnConfigEdit {
    pub proxy_listen: String,
    pub transport: String,
    pub ip_version: String,
    pub api_relay_enabled: bool,
    pub shared_relay_enabled: bool,
    pub api_relay_ech: String,
    pub hello_split: String,
    pub warp_enabled: bool,
    pub routing_enabled: bool,
    pub upstream_proxy_enabled: bool,
    pub upstream_proxy: String,
}

impl Default for VpnConfigEdit {
    fn default() -> Self {
        Self {
            proxy_listen: "127.0.0.1:10808".to_string(),
            transport: "h2".to_string(),
            ip_version: "auto".to_string(),
            api_relay_enabled: true,
            shared_relay_enabled: true,
            api_relay_ech: "on".to_string(),
            hello_split: "auto".to_string(),
            warp_enabled: true,
            routing_enabled: true,
            upstream_proxy_enabled: false,
            upstream_proxy: String::new(),
        }
    }
}

pub enum BgResult {
    Status(Result<VpnStatus, String>),
    Locations(Result<Vec<LocationItem>, String>),
    PingDone(Result<Vec<LocationItem>, String>),
    Settings(Result<Value, String>),
    Warp(Result<WarpInfo, String>),
    Routing(Result<RoutingInfo, String>),
    Accounts(Result<AccountsResponse, String>),
    TunPrograms(Result<Vec<TunProgram>, String>),
    Logs(Result<Vec<String>, String>),
    DnsTest(Result<String, String>),
    SignIn(Result<Value, String>),
    GitResult(Result<String, String>),
    ActionError(String),
}

pub struct AppState {
    pub tab: ActiveTab,
    pub lang: Lang,

    pub worker: Arc<Worker>,
    pub unlocker_events: Receiver<Event>,
    pub unlocker_status: Option<Status>,
    pub unlocker_logs: Vec<String>,
    pub own_proxy_input: String,
    pub custom_dns_input: String,

    pub vpn_process: VpnProcess,
    pub vpn_client: VpnClient,
    pub vpn_status: Option<VpnStatus>,
    pub locations: Vec<LocationItem>,
    pub location_search: String,
    pub auto_location: bool,
    pub selected_location: String,
    pub network_mode: NetworkMode,
    pub enable_sign_in_unlock: bool,
    pub enable_unlocker_proxy: bool,

    pub raw_vpn_config: Option<Value>,
    pub vpn_cfg_edit: VpnConfigEdit,
    pub warp_info: Option<WarpInfo>,
    pub routing_info: Option<RoutingInfo>,
    pub accounts_info: Option<AccountsResponse>,
    pub tun_programs: Vec<TunProgram>,
    pub vpn_logs: Vec<String>,

    pub pinging: bool,
    pub status_in_flight: bool,
    pub git_busy: bool,
    pub git_status_msg: Option<String>,
    pub signin_email: String,
    pub signin_password: String,
    pub signin_code: String,
    pub signin_session_id: Option<String>,
    pub signin_busy: bool,
    pub signin_message: Option<String>,
    pub bg_tx: Sender<BgResult>,
    pub bg_rx: Receiver<BgResult>,

    pub orchestrator_rx: Option<Receiver<OrchestratorEvent>>,
    pub orchestrator_progress: Option<String>,
    pub last_error: Option<String>,
    pub last_poll: Instant,
    pub flags: FlagCache,
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        install_fonts(&cc.egui_ctx);
        apply_dark_visuals(&cc.egui_ctx);

        let settings = Settings::load();
        let (ev_tx, unlocker_events) = mpsc::channel();
        let ctx_wake = cc.egui_ctx.clone();
        let worker = Arc::new(ops::spawn(ev_tx, Box::new(move || ctx_wake.request_repaint())));
        worker.send(Cmd::RefreshSystem);

        let mut vpn_process = VpnProcess::discover();
        let vpn_client = VpnClient::new("127.0.0.1:10820", vpn_process.data_dir.clone());
        let _ = vpn_process.ensure_running(&vpn_client);

        let (bg_tx, bg_rx) = mpsc::channel();

        let mut state = Self {
            tab: ActiveTab::ProxyUnlock,
            lang: Lang::Fa,
            worker,
            unlocker_events,
            unlocker_status: None,
            unlocker_logs: Vec::new(),
            own_proxy_input: settings.own_proxy,
            custom_dns_input: settings.custom_dns,
            vpn_process,
            vpn_client,
            vpn_status: None,
            locations: Vec::new(),
            location_search: String::new(),
            auto_location: true,
            selected_location: "NL".to_string(),
            network_mode: NetworkMode::SystemProxy,
            enable_sign_in_unlock: true,
            enable_unlocker_proxy: true,
            raw_vpn_config: None,
            vpn_cfg_edit: VpnConfigEdit::default(),
            warp_info: None,
            routing_info: None,
            accounts_info: None,
            tun_programs: Vec::new(),
            vpn_logs: Vec::new(),
            pinging: false,
            status_in_flight: false,
            git_busy: false,
            git_status_msg: None,
            signin_email: String::new(),
            signin_password: String::new(),
            signin_code: String::new(),
            signin_session_id: None,
            signin_busy: false,
            signin_message: None,
            bg_tx,
            bg_rx,
            orchestrator_rx: None,
            orchestrator_progress: None,
            last_error: None,
            last_poll: Instant::now() - Duration::from_secs(10),
            flags: FlagCache::default(),
        };
        state.refresh_vpn_all();
        state
    }

    pub fn poll(&mut self) {
        while let Ok(ev) = self.unlocker_events.try_recv() {
            match ev {
                Event::Status(st) => self.unlocker_status = Some(*st),
                Event::Log(_, line) => {
                    if self.unlocker_logs.len() >= 300 {
                        self.unlocker_logs.remove(0);
                    }
                    self.unlocker_logs.push(line);
                }
                _ => {}
            }
        }

        while let Ok(res) = self.bg_rx.try_recv() {
            match res {
                BgResult::Status(r) => {
                    self.status_in_flight = false;
                    if let Ok(st) = r {
                        if !st.selection.is_empty() && st.selection != "REC" {
                            self.selected_location = st.selection.clone();
                        }
                        self.vpn_status = Some(st);
                    }
                }
                BgResult::Locations(Ok(locs)) => self.locations = locs,
                BgResult::PingDone(r) => {
                    self.pinging = false;
                    match r {
                        Ok(locs) => {
                            self.locations = locs;
                            self.last_error = None;
                        }
                        Err(e) => self.last_error = Some(e),
                    }
                }
                BgResult::Settings(Ok(s)) => {
                    if let Some(cfg) = s.get("config").cloned() {
                        self.vpn_cfg_edit = parse_cfg_edit(&cfg);
                        self.raw_vpn_config = Some(cfg);
                    }
                }
                BgResult::Warp(Ok(w)) => self.warp_info = Some(w),
                BgResult::Routing(Ok(r)) => self.routing_info = Some(r),
                BgResult::Accounts(Ok(a)) => self.accounts_info = Some(a),
                BgResult::TunPrograms(Ok(t)) => self.tun_programs = t,
                BgResult::Logs(Ok(l)) => self.vpn_logs = l,
                BgResult::DnsTest(Ok(msg)) => self.vpn_logs.push(msg),
                BgResult::SignIn(r) => {
                    self.signin_busy = false;
                    match r {
                        Ok(v) => {
                            let id = v.get("id").and_then(|x| x.as_str()).map(|s| s.to_string());
                            let state_str = v.get("state").and_then(|x| x.as_str()).unwrap_or("");
                            let msg = v
                                .get("message")
                                .or_else(|| v.get("prompt"))
                                .or_else(|| v.get("error"))
                                .and_then(|x| x.as_str())
                                .unwrap_or(state_str);
                            if state_str == "done" || state_str == "complete" {
                                self.signin_session_id = None;
                                self.signin_password.clear();
                                self.signin_code.clear();
                                self.signin_message = Some("Signed in successfully.".to_string());
                                self.refresh_vpn_all();
                            } else {
                                if let Some(sid) = id {
                                    self.signin_session_id = Some(sid);
                                }
                                if !msg.is_empty() {
                                    self.signin_message = Some(msg.to_string());
                                }
                            }
                        }
                        Err(e) => self.signin_message = Some(e),
                    }
                }
                BgResult::GitResult(r) => {
                    self.git_busy = false;
                    match r {
                        Ok(msg) => self.git_status_msg = Some(msg),
                        Err(e) => self.git_status_msg = Some(e),
                    }
                }
                BgResult::ActionError(e) => self.last_error = Some(e),
                _ => {}
            }
        }

        let mut drained = Vec::new();
        let mut finished = false;
        if let Some(rx) = &self.orchestrator_rx {
            while let Ok(ev) = rx.try_recv() {
                if matches!(ev, OrchestratorEvent::Finished(_)) {
                    finished = true;
                }
                drained.push(ev);
            }
        }
        if finished {
            self.orchestrator_rx = None;
        }
        for ev in drained {
            match ev {
                OrchestratorEvent::Progress(step) => {
                    self.orchestrator_progress = Some(step);
                }
                OrchestratorEvent::Finished(res) => {
                    self.orchestrator_progress = None;
                    match res {
                        Ok(_) => self.last_error = None,
                        Err(e) => self.last_error = Some(e),
                    }
                    self.refresh_vpn_status();
                }
            }
        }

        if self.last_poll.elapsed() >= Duration::from_secs(2) {
            self.last_poll = Instant::now();
            self.refresh_vpn_status();
            if self.tab == ActiveTab::VpnSettings {
                let client = self.vpn_client.clone();
                let tx = self.bg_tx.clone();
                thread::spawn(move || {
                    let _ = tx.send(BgResult::Logs(client.get_logs()));
                });
            }
        }
    }

    pub fn refresh_vpn_status(&mut self) {
        if self.status_in_flight {
            return;
        }
        self.status_in_flight = true;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn refresh_vpn_all(&mut self) {
        self.refresh_vpn_status();
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = tx.send(BgResult::Locations(
                client.get_locations().map(|r| r.locations),
            ));
            let _ = tx.send(BgResult::Settings(client.get_settings()));
            let _ = tx.send(BgResult::Warp(client.get_warp()));
            let _ = tx.send(BgResult::Routing(client.get_routing()));
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
            let _ = tx.send(BgResult::TunPrograms(client.get_tun_programs()));
            let _ = tx.send(BgResult::Logs(client.get_logs()));
        });
    }

    pub fn trigger_ping_locations(&mut self) {
        if self.pinging {
            return;
        }
        self.pinging = true;
        self.last_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let res = client
                .ping_locations()
                .and_then(|_| client.get_locations().map(|r| r.locations));
            let _ = tx.send(BgResult::PingDone(res));
        });
    }

    pub fn save_vpn_settings(&mut self) {
        let mut cfg = self
            .raw_vpn_config
            .clone()
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(obj) = cfg.as_object_mut() {
            if let Some(proxy) = obj.get_mut("proxy").and_then(|v| v.as_object_mut()) {
                proxy.insert("listen".into(), Value::String(self.vpn_cfg_edit.proxy_listen.clone()));
                proxy.insert("transport".into(), Value::String(self.vpn_cfg_edit.transport.clone()));
                proxy.insert("ip_version".into(), Value::String(self.vpn_cfg_edit.ip_version.clone()));
            }
            if let Some(net) = obj.get_mut("network").and_then(|v| v.as_object_mut()) {
                net.insert("api_relay_enabled".into(), Value::Bool(self.vpn_cfg_edit.api_relay_enabled));
                net.insert("shared_relay_enabled".into(), Value::Bool(self.vpn_cfg_edit.shared_relay_enabled));
                net.insert("api_relay_ech".into(), Value::String(self.vpn_cfg_edit.api_relay_ech.clone()));
                net.insert("hello_split".into(), Value::String(self.vpn_cfg_edit.hello_split.clone()));
                net.insert("warp_enabled".into(), Value::Bool(self.vpn_cfg_edit.warp_enabled));
                net.insert("upstream_proxy_enabled".into(), Value::Bool(self.vpn_cfg_edit.upstream_proxy_enabled));
                net.insert("upstream_proxy".into(), Value::String(self.vpn_cfg_edit.upstream_proxy.clone()));
            }
            if let Some(routing) = obj.get_mut("routing").and_then(|v| v.as_object_mut()) {
                routing.insert("enabled".into(), Value::Bool(self.vpn_cfg_edit.routing_enabled));
            }
        }
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(e) = client.put_settings(cfg) {
                let _ = tx.send(BgResult::ActionError(e));
            } else {
                let _ = tx.send(BgResult::Settings(client.get_settings()));
            }
        });
    }

    pub fn reset_vpn_settings(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(e) = client.reset_settings() {
                let _ = tx.send(BgResult::ActionError(e));
            } else {
                let _ = tx.send(BgResult::Settings(client.get_settings()));
            }
        });
    }

    pub fn test_warp(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = client.test_warp();
            let _ = tx.send(BgResult::Warp(client.get_warp()));
        });
    }

    pub fn clear_warp(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = client.clear_warp();
            let _ = tx.send(BgResult::Warp(client.get_warp()));
        });
    }

    pub fn update_routing(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = client.update_routing();
            let _ = tx.send(BgResult::Routing(client.get_routing()));
        });
    }

    pub fn test_dns(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || match client.test_dns() {
            Ok(v) => {
                let _ = tx.send(BgResult::DnsTest(Ok(format!("DNS test: {v}"))));
            }
            Err(e) => {
                let _ = tx.send(BgResult::ActionError(e));
            }
        });
    }

    pub fn start_signin_email(&mut self) {
        if self.signin_busy {
            return;
        }
        self.signin_busy = true;
        self.signin_message = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let email = self.signin_email.trim().to_string();
        let pass = self.signin_password.clone();
        thread::spawn(move || {
            let _ = tx.send(BgResult::SignIn(client.signin_email(&email, &pass)));
        });
    }

    pub fn start_signin_browser(&mut self) {
        if self.signin_busy {
            return;
        }
        self.signin_busy = true;
        self.signin_message = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = tx.send(BgResult::SignIn(client.signin_browser()));
        });
    }

    pub fn submit_signin_code(&mut self) {
        let Some(sid) = self.signin_session_id.clone() else {
            return;
        };
        if self.signin_busy {
            return;
        }
        self.signin_busy = true;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let code = self.signin_code.trim().to_string();
        thread::spawn(move || {
            let _ = tx.send(BgResult::SignIn(client.signin_step(&sid, &code)));
        });
    }

    pub fn activate_account(&mut self, id: &str) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let id = id.to_string();
        thread::spawn(move || {
            let _ = client.activate_account(&id);
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn refresh_account(&mut self, id: &str) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let id = id.to_string();
        thread::spawn(move || {
            let _ = client.refresh_account(&id);
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
        });
    }

    pub fn delete_account(&mut self, id: &str) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let id = id.to_string();
        thread::spawn(move || {
            let _ = client.delete_account(&id);
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
        });
    }

    pub fn check_git_update(&mut self) {
        if self.git_busy {
            return;
        }
        self.git_busy = true;
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let repo = resolve_repo_dir();
            let res = run_git_cmd(&repo, &["fetch", "origin", "main"])
                .and_then(|_| run_git_cmd(&repo, &["status", "-sb"]))
                .and_then(|st| {
                    let log = run_git_cmd(&repo, &["log", "-1", "--oneline", "HEAD..origin/main"])
                        .unwrap_or_default();
                    if log.trim().is_empty() {
                        Ok(format!("{st}\nUp to date."))
                    } else {
                        Ok(format!("{st}\nAvailable:\n{log}"))
                    }
                });
            let _ = tx.send(BgResult::GitResult(res));
        });
    }

    pub fn pull_and_rebuild_git(&mut self) {
        if self.git_busy {
            return;
        }
        self.git_busy = true;
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let repo = resolve_repo_dir();
            let res = run_git_cmd(&repo, &["pull", "--ff-only", "origin", "main"]).and_then(|out| {
                let build = std::process::Command::new("bash")
                    .arg("-c")
                    .arg("cargo build --release && bash linux/install.sh")
                    .current_dir(&repo)
                    .output()
                    .map_err(|e| format!("Rebuild failed: {e}"))?;
                if build.status.success() {
                    Ok(format!("{out}\nRebuild & install completed. Restart app to use new version."))
                } else {
                    Err(String::from_utf8_lossy(&build.stderr).to_string())
                }
            });
            let _ = tx.send(BgResult::GitResult(res));
        });
    }

    pub fn start_connect_and_unlock(&mut self, params: ConnectParams) {
        if let Err(e) = self.vpn_process.ensure_running(&self.vpn_client) {
            self.last_error = Some(e);
            return;
        }
        self.last_error = None;
        self.orchestrator_rx = Some(spawn_connect_and_unlock(
            self.vpn_client.clone(),
            Arc::clone(&self.worker),
            params,
        ));
    }

    pub fn start_disconnect(&mut self, disable_sign_in_unlock: bool) {
        self.last_error = None;
        self.orchestrator_rx = Some(spawn_disconnect(
            self.vpn_client.clone(),
            Arc::clone(&self.worker),
            disable_sign_in_unlock,
        ));
    }
}

impl eframe::App for AppState {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        ui.ctx().request_repaint_after(Duration::from_millis(200));

        let lang = self.lang;
        let vpn_up = self
            .vpn_status
            .as_ref()
            .map(|s| s.is_running())
            .unwrap_or(false);

        let sidebar_panel = if lang.is_rtl() {
            egui::Panel::right("sidebar")
        } else {
            egui::Panel::left("sidebar")
        };

        sidebar_panel
            .exact_size(236.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(12, 16, 23))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(28, 37, 52)))
                    .inner_margin(egui::Margin::symmetric(14, 18)),
            )
            .show(ui, |ui| {
                let rtl = lang.is_rtl();
                let header_layout = if rtl {
                    egui::Layout::right_to_left(egui::Align::Center)
                } else {
                    egui::Layout::left_to_right(egui::Align::Center)
                };
                // Brand Header (bounded height so it never stretches vertically in RTL)
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 48.0),
                    header_layout,
                    |ui| {
                        ui.add(
                            egui::Image::from_bytes(
                                "bytes://app_icon.png",
                                include_bytes!("../../assets/icon.png"),
                            )
                            .fit_to_exact_size(egui::vec2(42.0, 42.0))
                            .corner_radius(10.0),
                        );

                        ui.add_space(6.0);
                        let text_align = if rtl {
                            egui::Align::RIGHT
                        } else {
                            egui::Align::LEFT
                        };
                        ui.with_layout(egui::Layout::top_down(text_align), |ui| {
                            ui.label(
                                RichText::new(tr(lang, "app_title"))
                                    .family(title_font())
                                    .size(19.0)
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                            ui.label(
                                RichText::new(tr(lang, "app_subtitle"))
                                    .size(10.5)
                                    .color(Color32::from_rgb(100, 116, 139)),
                            );
                        });
                    },
                );

                ui.add_space(18.0);
                ui.separator();
                ui.add_space(12.0);

                // Vertical Navigation Items with crisp vector icons
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::ProxyUnlock,
                    NavIcon::Shield,
                    tr(lang, "tab_proxy_unlock"),
                    lang.is_rtl(),
                );
                ui.add_space(6.0);
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::VpnSettings,
                    NavIcon::Sliders,
                    tr(lang, "tab_vpn_settings"),
                    lang.is_rtl(),
                );
                ui.add_space(6.0);
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::ClassicUnlocker,
                    NavIcon::Key,
                    tr(lang, "tab_classic"),
                    lang.is_rtl(),
                );
                ui.add_space(6.0);
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::About,
                    NavIcon::Info,
                    tr(lang, "tab_about"),
                    lang.is_rtl(),
                );

                // Push bottom controls to footer of sidebar
                let bottom_align = if rtl {
                    egui::Align::RIGHT
                } else {
                    egui::Align::LEFT
                };
                ui.with_layout(egui::Layout::bottom_up(bottom_align), |ui| {
                    ui.label(
                        RichText::new(tr(lang, "author_footer"))
                            .size(11.0)
                            .color(Color32::from_rgb(100, 116, 139)),
                    );
                    ui.add_space(8.0);

                    let lang_btn = egui::Button::new(
                        RichText::new(tr(lang, "lang_switch"))
                            .size(12.5)
                            .strong()
                            .color(Color32::from_rgb(226, 232, 240)),
                    )
                    .fill(Color32::from_rgb(22, 29, 41))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(38, 49, 68)))
                    .corner_radius(8.0)
                    .min_size(egui::vec2(ui.available_width(), 34.0));
                    if ui.add(lang_btn).clicked() {
                        self.lang = self.lang.toggle();
                    }

                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(18, 24, 34))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(32, 42, 58)))
                        .corner_radius(14.0)
                        .inner_margin(egui::Margin::symmetric(10, 4))
                        .show(ui, |ui| {
                            let status_layout = if rtl {
                                egui::Layout::right_to_left(egui::Align::Center)
                            } else {
                                egui::Layout::left_to_right(egui::Align::Center)
                            };
                            ui.with_layout(status_layout, |ui| {
                                let dot_col = if vpn_up {
                                    Color32::from_rgb(16, 185, 129)
                                } else {
                                    Color32::from_rgb(148, 163, 184)
                                };
                                let (dot_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(8.0, 8.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().circle_filled(dot_rect.center(), 3.5, dot_col);
                                ui.label(
                                    RichText::new(if vpn_up {
                                        tr(lang, "vpn_connected")
                                    } else {
                                        tr(lang, "vpn_ready")
                                    })
                                    .size(11.0)
                                    .color(Color32::from_rgb(203, 213, 225)),
                                );
                            });
                        });
                    ui.add_space(4.0);
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(14, 19, 27))
                    .inner_margin(20.0),
            )
            .show(ui, |ui| match self.tab {
                ActiveTab::ProxyUnlock => proxy_unlock_tab::render(ui, self, lang),
                ActiveTab::VpnSettings => vpn_settings_tab::render(ui, self, lang),
                ActiveTab::ClassicUnlocker => classic_unlocker_tab::render(ui, self, lang),
                ActiveTab::About => about_tab::render(ui, self, lang),
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.vpn_process.stop_if_owned(&self.vpn_client);
    }
}

#[derive(Clone, Copy)]
enum NavIcon {
    Shield,
    Sliders,
    Key,
    Info,
}

fn draw_nav_icon(painter: &egui::Painter, center: egui::Pos2, icon: NavIcon, color: Color32) {
    let stroke = egui::Stroke::new(1.7, color);
    match icon {
        NavIcon::Shield => {
            let pts = vec![
                egui::pos2(center.x, center.y - 7.0),
                egui::pos2(center.x + 6.0, center.y - 4.5),
                egui::pos2(center.x + 5.0, center.y + 2.5),
                egui::pos2(center.x, center.y + 7.0),
                egui::pos2(center.x - 5.0, center.y + 2.5),
                egui::pos2(center.x - 6.0, center.y - 4.5),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
            painter.circle_filled(center, 2.0, color);
        }
        NavIcon::Sliders => {
            for (dy, knob_x) in [(-4.5, -2.5), (0.0, 2.5), (4.5, -1.5)] {
                painter.line_segment(
                    [
                        egui::pos2(center.x - 6.5, center.y + dy),
                        egui::pos2(center.x + 6.5, center.y + dy),
                    ],
                    stroke,
                );
                painter.circle_filled(egui::pos2(center.x + knob_x, center.y + dy), 2.2, color);
            }
        }
        NavIcon::Key => {
            painter.circle_stroke(egui::pos2(center.x - 3.5, center.y), 3.5, stroke);
            painter.line_segment(
                [
                    egui::pos2(center.x, center.y),
                    egui::pos2(center.x + 7.0, center.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(center.x + 4.5, center.y),
                    egui::pos2(center.x + 4.5, center.y + 3.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(center.x + 7.0, center.y),
                    egui::pos2(center.x + 7.0, center.y + 3.0),
                ],
                stroke,
            );
        }
        NavIcon::Info => {
            painter.circle_stroke(center, 7.0, stroke);
            painter.circle_filled(egui::pos2(center.x, center.y - 3.2), 1.2, color);
            painter.line_segment(
                [
                    egui::pos2(center.x, center.y - 0.5),
                    egui::pos2(center.x, center.y + 4.0),
                ],
                stroke,
            );
        }
    }
}

fn resolve_repo_dir() -> std::path::PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join(".git").is_dir() {
            return cwd;
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    std::path::PathBuf::from(home).join("Downloads/mehran-unlocker")
}

fn run_git_cmd(repo: &std::path::Path, args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git failed: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

fn sidebar_nav_item(
    ui: &mut egui::Ui,
    current: &mut ActiveTab,
    target: ActiveTab,
    icon: NavIcon,
    label: &str,
    rtl: bool,
) {
    let selected = *current == target;
    let fill = if selected {
        Color32::from_rgb(17, 45, 66)
    } else {
        Color32::from_rgb(15, 20, 29)
    };
    let border = if selected {
        egui::Stroke::new(1.0, Color32::from_rgb(14, 116, 144))
    } else {
        egui::Stroke::new(1.0, Color32::TRANSPARENT)
    };
    let text_col = if selected {
        Color32::from_rgb(240, 249, 255)
    } else {
        Color32::from_rgb(148, 163, 184)
    };
    let icon_col = if selected {
        Color32::from_rgb(56, 189, 248)
    } else {
        Color32::from_rgb(100, 116, 139)
    };

    let desired = egui::vec2(ui.available_width(), 42.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    let bg = if resp.hovered() && !selected {
        Color32::from_rgb(22, 29, 41)
    } else {
        fill
    };
    ui.painter().rect(rect, 10.0, bg, border, egui::StrokeKind::Inside);

    if selected {
        let bar_x = if rtl { rect.right() - 5.5 } else { rect.left() + 2.0 };
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(bar_x, rect.top() + 8.0),
                egui::vec2(3.5, rect.height() - 16.0),
            ),
            2.0,
            icon_col,
        );
    }

    let icon_center = if rtl {
        egui::pos2(rect.right() - 22.0, rect.center().y)
    } else {
        egui::pos2(rect.left() + 22.0, rect.center().y)
    };
    draw_nav_icon(ui.painter(), icon_center, icon, icon_col);

    let text_pos = if rtl {
        egui::pos2(rect.right() - 40.0, rect.center().y)
    } else {
        egui::pos2(rect.left() + 40.0, rect.center().y)
    };
    let align = if rtl {
        egui::Align2::RIGHT_CENTER
    } else {
        egui::Align2::LEFT_CENTER
    };
    ui.painter().text(
        text_pos,
        align,
        label,
        egui::FontId::proportional(13.5),
        text_col,
    );

    if resp.clicked() {
        *current = target;
    }
}

fn parse_cfg_edit(cfg: &Value) -> VpnConfigEdit {
    let mut e = VpnConfigEdit::default();
    if let Some(p) = cfg.get("proxy") {
        if let Some(s) = p.get("listen").and_then(|v| v.as_str()) {
            e.proxy_listen = s.to_string();
        }
        if let Some(s) = p.get("transport").and_then(|v| v.as_str()) {
            e.transport = s.to_string();
        }
        if let Some(s) = p.get("ip_version").and_then(|v| v.as_str()) {
            e.ip_version = s.to_string();
        }
    }
    if let Some(n) = cfg.get("network") {
        if let Some(b) = n.get("api_relay_enabled").and_then(|v| v.as_bool()) {
            e.api_relay_enabled = b;
        }
        if let Some(b) = n.get("shared_relay_enabled").and_then(|v| v.as_bool()) {
            e.shared_relay_enabled = b;
        }
        if let Some(s) = n.get("api_relay_ech").and_then(|v| v.as_str()) {
            e.api_relay_ech = s.to_string();
        }
        if let Some(s) = n.get("hello_split").and_then(|v| v.as_str()) {
            e.hello_split = s.to_string();
        }
        if let Some(b) = n.get("warp_enabled").and_then(|v| v.as_bool()) {
            e.warp_enabled = b;
        }
        if let Some(b) = n.get("upstream_proxy_enabled").and_then(|v| v.as_bool()) {
            e.upstream_proxy_enabled = b;
        }
        if let Some(s) = n.get("upstream_proxy").and_then(|v| v.as_str()) {
            e.upstream_proxy = s.to_string();
        }
    }
    if let Some(r) = cfg.get("routing") {
        if let Some(b) = r.get("enabled").and_then(|v| v.as_bool()) {
            e.routing_enabled = b;
        }
    }
    e
}

fn apply_dark_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = Color32::from_rgb(15, 20, 28);
    visuals.panel_fill = Color32::from_rgb(15, 20, 28);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(26, 33, 46);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(36, 46, 64);
    ctx.set_visuals(visuals);
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "iransans".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/IRANSansX.ttf"
        ))),
    );
    fonts.font_data.insert(
        "btitr".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/BTitrBold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "notosans".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/NotoSans.ttf"
        ))),
    );

    // Body text: IRANSansX primary + NotoSans fallback
    let prop = fonts.families.entry(egui::FontFamily::Proportional).or_default();
    prop.insert(0, "notosans".to_string());
    prop.insert(0, "iransans".to_string());

    // Titles: B Titr Bold primary + IRANSansX + NotoSans fallback
    fonts.families.insert(
        egui::FontFamily::Name("btitr".into()),
        vec![
            "btitr".to_string(),
            "iransans".to_string(),
            "notosans".to_string(),
        ],
    );

    ctx.set_fonts(fonts);
}
