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
    spawn_connect_and_unlock, spawn_disconnect, spawn_switch_location, spawn_switch_mode,
    ConnectParams, NetworkMode, OrchestratorEvent,
};
use crate::vpn_client::{
    AccountsResponse, LocationItem, RoutingInfo, TunProgram, VpnClient, VpnStatus, WarpInfo,
};
use crate::vpn_process::{VpnProcess, VPN_API_ADDR, VPN_PROXY_ADDR};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    ProxyUnlock,
    Servers,
    VpnSettings,
    ClassicUnlocker,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSubTab {
    Accounts,
    Network,
    Routing,
    System,
}

#[derive(Debug, Clone)]
pub struct VpnConfigEdit {
    pub proxy_listen: String,
    pub proxy_username: String,
    pub proxy_password: String,
    pub proxy_server: String,
    pub transport: String,
    pub ip_version: String,
    pub upstream_connections: String,
    pub max_connections: String,
    pub idle_sleep: String,
    pub switch_threshold_percent: String,
    pub api_relay: String,
    pub api_relay_enabled: bool,
    pub shared_relay_enabled: bool,
    pub api_relay_ech: String,
    pub api_relay_ech_config: String,
    pub guardian_endpoint: String,
    pub hello_split: String,
    pub warp_enabled: bool,
    pub upstream_proxy_enabled: bool,
    pub upstream_proxy: String,
    pub upstream_proxy_username: String,
    pub upstream_proxy_password: String,
    pub dns_servers: String,
    pub dns_fallback: bool,
    pub routing_enabled: bool,
    pub routing_region: String,
    pub routing_direct: String,
    pub routing_block: String,
    pub routing_proxy: String,
    pub verbose_logging: bool,
}

impl Default for VpnConfigEdit {
    fn default() -> Self {
        Self {
            proxy_listen: VPN_PROXY_ADDR.to_string(),
            proxy_username: String::new(),
            proxy_password: String::new(),
            proxy_server: String::new(),
            transport: "h2".to_string(),
            ip_version: "auto".to_string(),
            upstream_connections: "1".to_string(),
            max_connections: "256".to_string(),
            idle_sleep: "15m0s".to_string(),
            switch_threshold_percent: "95".to_string(),
            api_relay: String::new(),
            api_relay_enabled: true,
            shared_relay_enabled: true,
            api_relay_ech: "on".to_string(),
            api_relay_ech_config: String::new(),
            guardian_endpoint: "https://vpn.mozilla.org".to_string(),
            hello_split: "auto".to_string(),
            warp_enabled: true,
            upstream_proxy_enabled: false,
            upstream_proxy: String::new(),
            upstream_proxy_username: String::new(),
            upstream_proxy_password: String::new(),
            dns_servers: "https://1.1.1.1/dns-query, https://8.8.8.8/dns-query, https://9.9.9.9/dns-query".to_string(),
            dns_fallback: true,
            routing_enabled: true,
            routing_region: crate::vpn_process::DEFAULT_IR_ROUTING_REGION.to_string(),
            routing_direct: crate::vpn_process::default_ir_direct_rules_text(),
            routing_block: String::new(),
            routing_proxy: String::new(),
            verbose_logging: false,
        }
    }
}

pub enum BgResult {
    Status(Result<VpnStatus, String>),
    Locations(Result<Vec<LocationItem>, String>),
    PingDone(Result<Vec<LocationItem>, String>),
    LivePingDone(Result<i64, String>),
    Settings(Result<Value, String>),
    Warp(Result<WarpInfo, String>),
    Routing(Result<RoutingInfo, String>),
    Accounts(Result<AccountsResponse, String>),
    TunPrograms(Result<Vec<TunProgram>, String>),
    Logs(Result<Vec<String>, String>),
    DnsTest(Result<String, String>),
    DiagnosticMsg(String),
    RoutingTestResult(String),
    Connections(String),
    BackupData(String),
    SignIn(Result<Value, String>),
    GitResult(Result<String, String>),
    UpdateCheckResult(Result<crate::updater::UpdateCheck, String>),
    StartupUpdate(Option<crate::updater::UpdateCheck>),
    #[allow(dead_code)]
    RollbackMode { prev: NetworkMode, err: String },
    RollbackLocation { prev_auto: bool, prev_loc: String, err: String },
    RollbackAccounts { prev: Option<AccountsResponse>, err: String },
    ActionError(String),
}

pub struct AppState {
    pub tab: ActiveTab,
    pub settings_subtab: SettingsSubTab,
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
    pub live_pinging: bool,
    pub live_ping_ms: Option<i64>,
    pub status_in_flight: bool,
    pub git_busy: bool,
    pub git_status_msg: Option<String>,
    pub latest_release_url: Option<String>,
    pub update_available: bool,
    pub pending_mode_rollback: Option<NetworkMode>,
    pub pending_location_rollback: Option<(bool, String)>,
    pub signin_email: String,
    pub signin_password: String,
    pub signin_code: String,
    pub signin_session_id: Option<String>,
    pub signin_step: Option<String>,
    pub signin_busy: bool,
    pub signin_message: Option<String>,
    pub signin_error: Option<String>,
    pub signin_captcha_uri: Option<String>,
    pub signin_captcha_bytes: Option<Vec<u8>>,
    pub signin_captcha_seq: u64,
    pub signin_captcha_texture: Option<egui::TextureHandle>,
    pub routing_test_target: String,
    pub routing_test_result: Option<String>,
    pub diagnostic_msg: Option<String>,
    pub active_connections_text: Option<String>,
    pub backup_json_text: String,
    pub bg_tx: Sender<BgResult>,
    pub bg_rx: Receiver<BgResult>,

    pub orchestrator_rx: Option<Receiver<OrchestratorEvent>>,
    pub orchestrator_progress: Option<String>,
    pub last_error: Option<String>,
    pub last_poll: Instant,
    pub flags: FlagCache,
    pub tray_rx: Option<Receiver<crate::tray::TrayCommand>>,
    pub force_quit: bool,
    pub show_close_prompt: bool,
    pub show_signin_modal: bool,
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
        let vpn_client = VpnClient::new(VPN_API_ADDR, vpn_process.data_dir.clone());
        let _ = vpn_process.ensure_running(&vpn_client);

        let (bg_tx, bg_rx) = mpsc::channel();
        // Wait for our newly spawned VPN core in background, then populate UI
        {
            let client = vpn_client.clone();
            let tx = bg_tx.clone();
            thread::spawn(move || {
                let start = Instant::now();
                while !client.is_alive() && start.elapsed() < Duration::from_secs(6) {
                    thread::sleep(Duration::from_millis(150));
                }
                let _ = tx.send(BgResult::Status(client.get_status()));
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
        // Lightweight background check for newer GitHub releases on startup
        {
            let tx = bg_tx.clone();
            thread::spawn(move || {
                let _ = tx.send(BgResult::StartupUpdate(
                    crate::updater::check_release_on_startup(),
                ));
            });
        }

        let tray_rx = crate::tray::spawn_tray(&cc.egui_ctx);

        let mut state = Self {
            tab: ActiveTab::ProxyUnlock,
            settings_subtab: SettingsSubTab::Network,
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
            live_pinging: false,
            live_ping_ms: None,
            status_in_flight: false,
            git_busy: false,
            git_status_msg: None,
            latest_release_url: None,
            update_available: false,
            pending_mode_rollback: None,
            pending_location_rollback: None,
            signin_email: String::new(),
            signin_password: String::new(),
            signin_code: String::new(),
            signin_session_id: None,
            signin_step: None,
            signin_busy: false,
            signin_message: None,
            signin_error: None,
            signin_captcha_uri: None,
            signin_captcha_bytes: None,
            signin_captcha_seq: 0,
            signin_captcha_texture: None,
            routing_test_target: "google.com".to_string(),
            routing_test_result: None,
            diagnostic_msg: None,
            active_connections_text: None,
            backup_json_text: String::new(),
            bg_tx,
            bg_rx,
            orchestrator_rx: None,
            orchestrator_progress: None,
            last_error: None,
            last_poll: Instant::now() - Duration::from_secs(10),
            flags: FlagCache::default(),
            tray_rx,
            force_quit: false,
            show_close_prompt: false,
            show_signin_modal: false,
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
                    match r {
                        Ok(st) => {
                            if !st.selection.is_empty() && st.selection != "REC" {
                                self.selected_location = st.selection.clone();
                            }
                            self.vpn_status = Some(st);
                        }
                        Err(e) => {
                            if self.vpn_status.is_some() {
                                self.last_error = Some(e);
                            }
                        }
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
                BgResult::LivePingDone(r) => {
                    self.live_pinging = false;
                    match r {
                        Ok(ms) => self.live_ping_ms = Some(ms),
                        Err(e) => self.last_error = Some(e),
                    }
                }
                BgResult::Settings(Ok(s)) => {
                    if let Some(cfg) = s.get("config").cloned() {
                        self.vpn_cfg_edit = parse_cfg_edit(&cfg);
                        self.raw_vpn_config = Some(cfg);
                    }
                    self.refresh_vpn_status();
                }
                BgResult::Warp(Ok(w)) => self.warp_info = Some(w),
                BgResult::Routing(Ok(r)) => self.routing_info = Some(r),
                BgResult::Accounts(Ok(a)) => self.accounts_info = Some(a),
                BgResult::TunPrograms(Ok(t)) => self.tun_programs = t,
                BgResult::Logs(Ok(l)) => self.vpn_logs = l,
                BgResult::DnsTest(Ok(msg)) => {
                    self.diagnostic_msg = Some(msg.clone());
                    self.vpn_logs.push(msg);
                }
                BgResult::DiagnosticMsg(msg) => self.diagnostic_msg = Some(msg),
                BgResult::RoutingTestResult(msg) => self.routing_test_result = Some(msg),
                BgResult::Connections(msg) => self.active_connections_text = Some(msg),
                BgResult::BackupData(json_str) => self.backup_json_text = json_str,
                BgResult::SignIn(r) => match r {
                    Ok(v) => {
                        let id = v.get("id").and_then(|x| x.as_str()).map(|s| s.to_string());
                        let step = v
                            .get("step")
                            .or_else(|| v.get("state"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("");
                        let msg = v.get("message").and_then(|x| x.as_str()).unwrap_or("");
                        let err = v.get("error").and_then(|x| x.as_str()).unwrap_or("");

                        match step {
                            "working" => {
                                self.signin_busy = true;
                                if let Some(sid) = id {
                                    self.signin_session_id = Some(sid);
                                }
                                self.signin_step = Some("working".to_string());
                                self.signin_error = None;
                                self.signin_message = if msg.is_empty() {
                                    None
                                } else {
                                    Some(msg.to_string())
                                };
                            }
                            "done" | "complete" => {
                                self.signin_busy = false;
                                self.signin_session_id = None;
                                self.signin_step = None;
                                self.signin_password.clear();
                                self.signin_code.clear();
                                self.signin_captcha_uri = None;
                                self.signin_captcha_bytes = None;
                                self.signin_captcha_texture = None;
                                self.signin_error = None;
                                self.signin_message = Some(tr(self.lang, "signin_success").to_string());
                                self.show_signin_modal = false;
                                self.refresh_vpn_all();
                            }
                            "failed" | "cancelled" => {
                                self.signin_busy = false;
                                self.signin_session_id = None;
                                self.signin_step = None;
                                self.signin_code.clear();
                                self.signin_captcha_uri = None;
                                self.signin_captcha_bytes = None;
                                self.signin_captcha_texture = None;
                                self.signin_message = if msg.is_empty() {
                                    None
                                } else {
                                    Some(msg.to_string())
                                };
                                self.signin_error = if !err.is_empty() {
                                    Some(err.to_string())
                                } else if !msg.is_empty() {
                                    Some(msg.to_string())
                                } else {
                                    Some(step.to_string())
                                };
                            }
                            "" => {
                                // Direct success response (e.g. /api/signin/browser returning account object)
                                self.signin_busy = false;
                                self.signin_session_id = None;
                                self.signin_step = None;
                                self.signin_password.clear();
                                self.signin_code.clear();
                                self.signin_captcha_uri = None;
                                self.signin_captcha_bytes = None;
                                self.signin_captcha_texture = None;
                                self.signin_error = None;
                                self.signin_message = Some(tr(self.lang, "signin_success").to_string());
                                self.show_signin_modal = false;
                                self.refresh_vpn_all();
                            }
                            other => {
                                // Interactive step: need_email_code, need_totp, need_unblock_code, need_captcha, need_email_link
                                self.signin_busy = false;
                                if let Some(sid) = id {
                                    self.signin_session_id = Some(sid);
                                }
                                self.signin_step = Some(other.to_string());
                                self.signin_code.clear();
                                if other == "need_captcha" {
                                    if let Some((ext, bytes)) = v
                                        .get("captcha")
                                        .and_then(|x| x.as_str())
                                        .and_then(decode_data_url_image)
                                    {
                                        self.signin_captcha_seq += 1;
                                        self.signin_captcha_uri = Some(format!(
                                            "bytes://signin_captcha_{}.{}",
                                            self.signin_captcha_seq, ext
                                        ));
                                        self.signin_captcha_bytes = Some(bytes);
                                        self.signin_captcha_texture = None;
                                    }
                                } else {
                                    self.signin_captcha_uri = None;
                                    self.signin_captcha_bytes = None;
                                    self.signin_captcha_texture = None;
                                }
                                self.signin_message = if msg.is_empty() {
                                    None
                                } else {
                                    Some(msg.to_string())
                                };
                                self.signin_error = if err.is_empty() {
                                    None
                                } else {
                                    Some(err.to_string())
                                };
                            }
                        }
                    }
                    Err(e) => {
                        self.signin_busy = false;
                        self.signin_error = Some(e);
                    }
                }
                BgResult::GitResult(r) => {
                    self.git_busy = false;
                    match r {
                        Ok(msg) => self.git_status_msg = Some(msg),
                        Err(e) => self.git_status_msg = Some(e),
                    }
                }
                BgResult::UpdateCheckResult(r) => {
                    self.git_busy = false;
                    match r {
                        Ok(chk) => {
                            self.update_available = chk.release_url.is_some();
                            self.git_status_msg = Some(chk.summary);
                            self.latest_release_url = chk.release_url;
                        }
                        Err(e) => {
                            self.git_status_msg = Some(e);
                            self.latest_release_url = None;
                        }
                    }
                }
                BgResult::StartupUpdate(Some(chk)) => {
                    self.update_available = true;
                    self.latest_release_url = chk.release_url;
                    self.git_status_msg = Some(chk.summary);
                }
                BgResult::StartupUpdate(None) => {}
                BgResult::RollbackMode { prev, err } => {
                    self.network_mode = prev;
                    self.last_error = Some(err);
                }
                BgResult::RollbackLocation {
                    prev_auto,
                    prev_loc,
                    err,
                } => {
                    self.auto_location = prev_auto;
                    self.selected_location = prev_loc;
                    self.last_error = Some(err);
                }
                BgResult::RollbackAccounts { prev, err } => {
                    self.accounts_info = prev;
                    self.last_error = Some(err);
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
                        Ok(_) => {
                            self.last_error = None;
                            self.pending_mode_rollback = None;
                            self.pending_location_rollback = None;
                        }
                        Err(e) => {
                            if let Some(prev_mode) = self.pending_mode_rollback.take() {
                                self.network_mode = prev_mode;
                            }
                            if let Some((prev_auto, prev_loc)) =
                                self.pending_location_rollback.take()
                            {
                                self.auto_location = prev_auto;
                                self.selected_location = prev_loc;
                            }
                            self.last_error = Some(e);
                        }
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

    pub fn has_account(&self) -> bool {
        let has_in_list = self
            .accounts_info
            .as_ref()
            .is_some_and(|a| a.accounts.iter().any(|acc| !acc.email.trim().is_empty()));
        let has_active = self.vpn_status.as_ref().is_some_and(|s| {
            s.active_account
                .get("email")
                .and_then(|e| e.as_str())
                .is_some_and(|e| !e.trim().is_empty())
        });
        has_in_list || has_active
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
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn trigger_live_ping(&mut self) {
        if self.live_pinging {
            return;
        }
        self.live_pinging = true;
        self.last_error = None;
        let proxy_addr = self
            .vpn_status
            .as_ref()
            .map(|s| s.proxy_addr())
            .unwrap_or_else(|| crate::vpn_process::VPN_PROXY_ADDR.to_string());
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let res = (|| -> Result<i64, String> {
                use std::io::{Read, Write};
                use std::net::{SocketAddr, TcpStream};
                let addr: SocketAddr = proxy_addr
                    .parse()
                    .map_err(|e| format!("Invalid proxy address: {e}"))?;
                let start = Instant::now();
                let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4))
                    .map_err(|e| format!("Proxy connect failed: {e}"))?;
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                let req = "CONNECT www.google.com:443 HTTP/1.1\r\nHost: www.google.com:443\r\n\r\n";
                stream
                    .write_all(req.as_bytes())
                    .map_err(|e| format!("Ping write failed: {e}"))?;
                let mut buf = [0u8; 256];
                let n = stream
                    .read(&mut buf)
                    .map_err(|e| format!("Ping read failed: {e}"))?;
                let resp = String::from_utf8_lossy(&buf[..n]);
                if resp.contains("200") {
                    Ok(start.elapsed().as_millis().max(1) as i64)
                } else {
                    Err(format!(
                        "Ping failed: {}",
                        resp.lines().next().unwrap_or("unexpected response")
                    ))
                }
            })();
            let _ = tx.send(BgResult::LivePingDone(res));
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
                proxy.insert("username".into(), Value::String(self.vpn_cfg_edit.proxy_username.clone()));
                proxy.insert("password".into(), Value::String(self.vpn_cfg_edit.proxy_password.clone()));
                proxy.insert("server".into(), Value::String(self.vpn_cfg_edit.proxy_server.clone()));
                proxy.insert("transport".into(), Value::String(self.vpn_cfg_edit.transport.clone()));
                proxy.insert("ip_version".into(), Value::String(self.vpn_cfg_edit.ip_version.clone()));
                if let Ok(n) = self.vpn_cfg_edit.upstream_connections.trim().parse::<u64>() {
                    proxy.insert("upstream_connections".into(), Value::Number(n.into()));
                }
                if let Ok(n) = self.vpn_cfg_edit.max_connections.trim().parse::<u64>() {
                    proxy.insert("max_connections".into(), Value::Number(n.into()));
                }
                proxy.insert("idle_sleep".into(), Value::String(self.vpn_cfg_edit.idle_sleep.clone()));
            }
            if let Some(acc) = obj.get_mut("accounts").and_then(|v| v.as_object_mut()) {
                if let Ok(n) = self.vpn_cfg_edit.switch_threshold_percent.trim().parse::<u64>() {
                    acc.insert("switch_threshold_percent".into(), Value::Number(n.into()));
                }
            }
            if let Some(net) = obj.get_mut("network").and_then(|v| v.as_object_mut()) {
                net.insert("api_relay".into(), Value::String(self.vpn_cfg_edit.api_relay.clone()));
                net.insert("api_relay_enabled".into(), Value::Bool(self.vpn_cfg_edit.api_relay_enabled));
                net.insert("shared_relay_enabled".into(), Value::Bool(self.vpn_cfg_edit.shared_relay_enabled));
                net.insert("api_relay_ech".into(), Value::String(self.vpn_cfg_edit.api_relay_ech.clone()));
                net.insert("api_relay_ech_config".into(), Value::String(self.vpn_cfg_edit.api_relay_ech_config.clone()));
                net.insert("guardian_endpoint".into(), Value::String(self.vpn_cfg_edit.guardian_endpoint.clone()));
                net.insert("hello_split".into(), Value::String(self.vpn_cfg_edit.hello_split.clone()));
                net.insert("warp_enabled".into(), Value::Bool(self.vpn_cfg_edit.warp_enabled));
                net.insert("upstream_proxy_enabled".into(), Value::Bool(self.vpn_cfg_edit.upstream_proxy_enabled));
                net.insert("upstream_proxy".into(), Value::String(self.vpn_cfg_edit.upstream_proxy.clone()));
                net.insert("upstream_proxy_username".into(), Value::String(self.vpn_cfg_edit.upstream_proxy_username.clone()));
                net.insert("upstream_proxy_password".into(), Value::String(self.vpn_cfg_edit.upstream_proxy_password.clone()));
            }
            if let Some(dns) = obj.get_mut("dns").and_then(|v| v.as_object_mut()) {
                let servers: Vec<Value> = self
                    .vpn_cfg_edit
                    .dns_servers
                    .split([',', '\n'])
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| Value::String(s.to_string()))
                    .collect();
                dns.insert("servers".into(), Value::Array(servers));
                dns.insert("fallback_to_system".into(), Value::Bool(self.vpn_cfg_edit.dns_fallback));
            }
            let routing_obj = obj.entry("routing").or_insert_with(|| serde_json::json!({}));
            if let Some(routing) = routing_obj.as_object_mut() {
                if self.vpn_cfg_edit.routing_region.trim().is_empty() {
                    self.vpn_cfg_edit.routing_region =
                        crate::vpn_process::DEFAULT_IR_ROUTING_REGION.to_string();
                }
                if self.vpn_cfg_edit.routing_enabled
                    && self.vpn_cfg_edit.routing_direct.trim().is_empty()
                {
                    self.vpn_cfg_edit.routing_direct =
                        crate::vpn_process::default_ir_direct_rules_text();
                }
                routing.insert("enabled".into(), Value::Bool(self.vpn_cfg_edit.routing_enabled));
                routing.insert(
                    "region".into(),
                    Value::String(self.vpn_cfg_edit.routing_region.trim().to_string()),
                );
                for (key, raw) in [
                    ("direct", &self.vpn_cfg_edit.routing_direct),
                    ("block", &self.vpn_cfg_edit.routing_block),
                    ("proxy", &self.vpn_cfg_edit.routing_proxy),
                ] {
                    let arr: Vec<Value> = raw
                        .split([',', '\n'])
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .map(|s| Value::String(s.to_string()))
                        .collect();
                    routing.insert(key.into(), Value::Array(arr));
                }
            }
            let log_obj = obj.entry("logging").or_insert_with(|| serde_json::json!({}));
            if let Some(l) = log_obj.as_object_mut() {
                l.insert("verbose".into(), Value::Bool(self.vpn_cfg_edit.verbose_logging));
            }
        }
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(e) = client.put_settings(cfg) {
                let _ = tx.send(BgResult::ActionError(e));
            } else {
                let _ = tx.send(BgResult::Settings(client.get_settings()));
                let _ = tx.send(BgResult::DiagnosticMsg("Settings saved.".to_string()));
            }
        });
    }

    pub fn restart_proxy(&mut self) {
        if !self.has_account() {
            self.last_error = Some(tr(self.lang, "err_email_required").to_string());
            return;
        }
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || match client.restart_proxy() {
            Ok(_) => {
                let _ = tx.send(BgResult::DiagnosticMsg("Proxy restarted.".to_string()));
                let _ = tx.send(BgResult::Status(client.get_status()));
            }
            Err(e) => {
                let _ = tx.send(BgResult::ActionError(e));
            }
        });
    }

    pub fn test_relay(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || match client.test_relay() {
            Ok(v) => {
                let _ = tx.send(BgResult::DiagnosticMsg(format!("Relay test: {v}")));
            }
            Err(e) => {
                let _ = tx.send(BgResult::ActionError(e));
            }
        });
    }

    pub fn test_upstream_proxy(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || match client.test_upstream_proxy() {
            Ok(v) => {
                let _ = tx.send(BgResult::DiagnosticMsg(format!("Upstream proxy test: {v}")));
            }
            Err(e) => {
                let _ = tx.send(BgResult::ActionError(e));
            }
        });
    }

    pub fn test_routing(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let target = self.routing_test_target.trim().to_string();
        thread::spawn(move || match client.test_routing(&target) {
            Ok(v) => {
                let _ = tx.send(BgResult::RoutingTestResult(v.to_string()));
            }
            Err(e) => {
                let _ = tx.send(BgResult::RoutingTestResult(e));
            }
        });
    }

    pub fn refresh_connections(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || match client.get_connections() {
            Ok(v) => {
                let pretty = serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string());
                let _ = tx.send(BgResult::Connections(pretty));
            }
            Err(e) => {
                let _ = tx.send(BgResult::Connections(e));
            }
        });
    }

    pub fn export_backup(&mut self) {
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || match client.export_backup() {
            Ok(v) => {
                let pretty = serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string());
                let _ = tx.send(BgResult::BackupData(pretty));
            }
            Err(e) => {
                let _ = tx.send(BgResult::ActionError(e));
            }
        });
    }

    pub fn import_backup(&mut self) {
        let raw = self.backup_json_text.trim().to_string();
        let Ok(val) = serde_json::from_str::<Value>(&raw) else {
            self.last_error = Some("Invalid backup JSON".to_string());
            return;
        };
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || match client.import_backup(val) {
            Ok(_) => {
                let _ = tx.send(BgResult::DiagnosticMsg("Backup imported.".to_string()));
                let _ = tx.send(BgResult::Accounts(client.get_accounts()));
                let _ = tx.send(BgResult::Settings(client.get_settings()));
            }
            Err(e) => {
                let _ = tx.send(BgResult::ActionError(e));
            }
        });
    }

    pub fn toggle_account_enabled(&mut self, id: &str, enabled: bool) {
        self.last_error = None;
        let prev = self.accounts_info.clone();
        if let Some(info) = &mut self.accounts_info {
            if let Some(acc) = info.accounts.iter_mut().find(|a| a.id == id) {
                acc.enabled = enabled;
            }
        }
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let id = id.to_string();
        thread::spawn(move || {
            if let Err(err) = client.set_account_enabled(&id, enabled) {
                let _ = tx.send(BgResult::RollbackAccounts { prev, err });
            }
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn reset_vpn_settings(&mut self) {
        self.last_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(e) = client.reset_settings() {
                let _ = tx.send(BgResult::ActionError(e));
            } else {
                let _ = tx.send(BgResult::Settings(client.get_settings()));
                let _ = tx.send(BgResult::DiagnosticMsg("Settings reset.".to_string()));
            }
        });
    }

    pub fn test_warp(&mut self) {
        self.last_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(e) = client.test_warp() {
                let _ = tx.send(BgResult::ActionError(e));
            }
            let _ = tx.send(BgResult::Warp(client.get_warp()));
        });
    }

    pub fn clear_warp(&mut self) {
        self.last_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(e) = client.clear_warp() {
                let _ = tx.send(BgResult::ActionError(e));
            }
            let _ = tx.send(BgResult::Warp(client.get_warp()));
        });
    }

    pub fn reset_routing_to_iran_default(&mut self) {
        self.vpn_cfg_edit.routing_enabled = true;
        self.vpn_cfg_edit.routing_region = crate::vpn_process::DEFAULT_IR_ROUTING_REGION.to_string();
        self.vpn_cfg_edit.routing_direct = crate::vpn_process::default_ir_direct_rules_text();
        self.save_vpn_settings();
    }

    pub fn update_routing(&mut self) {
        self.last_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(e) = client.update_routing() {
                let _ = tx.send(BgResult::ActionError(e));
            }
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
        let email = self.signin_email.trim().to_string();
        let pass = self.signin_password.clone();
        if email.is_empty() || pass.is_empty() {
            self.signin_error = Some(tr(self.lang, "signin_email_required").to_string());
            return;
        }
        self.signin_busy = true;
        self.signin_message = None;
        self.signin_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let initial = client.signin_email(&email, &pass);
            poll_signin_until_ready(&client, initial, &tx);
        });
    }

    pub fn start_signin_browser(&mut self) {
        if self.signin_busy {
            return;
        }
        self.signin_busy = true;
        self.signin_message = None;
        self.signin_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let res = crate::browser_signin::run_browser_signin(&client);
            let _ = tx.send(BgResult::SignIn(res));
        });
    }

    pub fn submit_signin_step_value(&mut self, value: String) {
        let Some(sid) = self.signin_session_id.clone() else {
            return;
        };
        if self.signin_busy || value.trim().is_empty() {
            return;
        }
        self.signin_busy = true;
        self.signin_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let val = value.trim().to_string();
        thread::spawn(move || {
            let initial = match client.signin_step(&sid, &val) {
                Err(ref e) if e.contains("409") => client.get_signin_status(&sid),
                other => other,
            };
            poll_signin_until_ready(&client, initial, &tx);
        });
    }

    pub fn submit_signin_code(&mut self) {
        let code = self.signin_code.trim().to_string();
        self.submit_signin_step_value(code);
    }

    pub fn cancel_signin(&mut self) {
        let sid = self.signin_session_id.take();
        self.signin_step = None;
        self.signin_busy = false;
        self.signin_code.clear();
        self.signin_captcha_uri = None;
        self.signin_captcha_bytes = None;
        self.signin_message = None;
        self.signin_error = None;
        if let Some(id) = sid {
            let client = self.vpn_client.clone();
            thread::spawn(move || {
                let _ = client.cancel_signin(&id);
            });
        }
    }

    pub fn activate_account(&mut self, id: &str) {
        self.last_error = None;
        let prev = self.accounts_info.clone();
        if let Some(info) = &mut self.accounts_info {
            for acc in &mut info.accounts {
                acc.active = acc.id == id;
            }
        }
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let id = id.to_string();
        thread::spawn(move || {
            if let Err(err) = client.activate_account(&id) {
                let _ = tx.send(BgResult::RollbackAccounts { prev, err });
            }
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn refresh_account(&mut self, id: &str) {
        self.last_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let id = id.to_string();
        thread::spawn(move || {
            if let Err(e) = client.refresh_account(&id) {
                let _ = tx.send(BgResult::ActionError(e));
            }
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn delete_account(&mut self, id: &str) {
        self.last_error = None;
        let prev = self.accounts_info.clone();
        if let Some(info) = &mut self.accounts_info {
            info.accounts.retain(|a| a.id != id);
        }
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let id = id.to_string();
        thread::spawn(move || {
            if let Err(err) = client.delete_account(&id) {
                let _ = tx.send(BgResult::RollbackAccounts { prev, err });
            }
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn reorder_accounts(&mut self, ids: Vec<String>) {
        self.last_error = None;
        let prev = self.accounts_info.clone();
        if let Some(info) = &mut self.accounts_info {
            let mut reordered = Vec::with_capacity(info.accounts.len());
            for id in &ids {
                if let Some(pos) = info.accounts.iter().position(|a| &a.id == id) {
                    reordered.push(info.accounts.remove(pos));
                }
            }
            reordered.append(&mut info.accounts);
            info.accounts = reordered;
        }
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            if let Err(err) = client.reorder_accounts(&ids) {
                let _ = tx.send(BgResult::RollbackAccounts { prev, err });
            }
            let _ = tx.send(BgResult::Accounts(client.get_accounts()));
            let _ = tx.send(BgResult::Status(client.get_status()));
        });
    }

    pub fn check_git_update(&mut self) {
        if self.git_busy {
            return;
        }
        self.git_busy = true;
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = tx.send(BgResult::UpdateCheckResult(crate::updater::check_update()));
        });
    }

    pub fn pull_and_rebuild_git(&mut self) {
        if self.git_busy {
            return;
        }
        self.git_busy = true;
        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let _ = tx.send(BgResult::GitResult(crate::updater::pull_and_rebuild()));
        });
    }

    pub fn start_connect_and_unlock(&mut self, params: ConnectParams) {
        if !self.has_account() {
            self.last_error = Some(tr(self.lang, "err_email_required").to_string());
            return;
        }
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
        self.live_ping_ms = None;
        self.live_pinging = false;
        self.last_error = None;
        self.orchestrator_rx = Some(spawn_disconnect(
            self.vpn_client.clone(),
            Arc::clone(&self.worker),
            disable_sign_in_unlock,
        ));
    }

    pub fn start_switch_mode(&mut self, mode: NetworkMode) {
        if !self.has_account() {
            return;
        }
        let prev = self.network_mode;
        self.network_mode = mode;
        self.pending_mode_rollback = Some(prev);
        self.last_error = None;
        self.orchestrator_rx = Some(spawn_switch_mode(self.vpn_client.clone(), mode));
    }

    pub fn start_switch_location(&mut self, code: &str) {
        if !self.has_account() {
            return;
        }
        let prev_auto = self.auto_location;
        let prev_loc = self.selected_location.clone();
        self.auto_location = code == "REC" || code.is_empty();
        if !self.auto_location {
            self.selected_location = code.to_string();
        }
        self.pending_location_rollback = Some((prev_auto, prev_loc));
        self.last_error = None;
        self.orchestrator_rx = Some(spawn_switch_location(
            self.vpn_client.clone(),
            code.to_string(),
        ));
    }

    pub fn apply_location_selection(&mut self, code: &str) {
        if !self.has_account() {
            return;
        }
        let prev_auto = self.auto_location;
        let prev_loc = self.selected_location.clone();
        self.auto_location = code == "REC" || code.is_empty();
        if !self.auto_location {
            self.selected_location = code.to_string();
        }
        self.last_error = None;
        let client = self.vpn_client.clone();
        let tx = self.bg_tx.clone();
        let code = code.to_string();
        thread::spawn(move || {
            if let Err(err) = client.set_location(&code) {
                let _ = tx.send(BgResult::RollbackLocation {
                    prev_auto,
                    prev_loc,
                    err,
                });
            } else {
                let _ = tx.send(BgResult::Status(client.get_status()));
            }
        });
    }
}

impl eframe::App for AppState {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        let ctx = ui.ctx().clone();
        if let Some(rx) = &self.tray_rx {
            while let Ok(cmd) = rx.try_recv() {
                match cmd {
                    crate::tray::TrayCommand::Show => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                    crate::tray::TrayCommand::Quit => {
                        self.force_quit = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        }
        if !self.force_quit && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.show_close_prompt = true;
        }
        ctx.request_repaint_after(Duration::from_millis(200));

        let lang = self.lang;

        let sidebar_panel = if lang.is_rtl() {
            egui::Panel::right("sidebar")
        } else {
            egui::Panel::left("sidebar")
        };

        let border_stroke = egui::Stroke::new(1.0, Color32::from_rgb(28, 38, 52));
        sidebar_panel
            .exact_size(214.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(12, 16, 23))
                    .stroke(border_stroke)
                    .inner_margin(egui::Margin::symmetric(12, 16)),
            )
            .show(ui, |ui| {
                let rtl = lang.is_rtl();
                let header_layout = if rtl {
                    egui::Layout::right_to_left(egui::Align::Center)
                } else {
                    egui::Layout::left_to_right(egui::Align::Center)
                };
                // Compact Brand Header (bounded height so it never stretches vertically in RTL)
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 36.0),
                    header_layout,
                    |ui| {
                        ui.add(
                            egui::Image::from_bytes(
                                "bytes://app_icon.png",
                                include_bytes!("../../assets/icon.png"),
                            )
                            .fit_to_exact_size(egui::vec2(32.0, 32.0))
                            .corner_radius(8.0),
                        );

                        ui.add_space(6.0);
                        let text_align = if rtl {
                            egui::Align::RIGHT
                        } else {
                            egui::Align::LEFT
                        };
                        ui.with_layout(egui::Layout::top_down(text_align), |ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new(tr(lang, "app_title"))
                                    .family(title_font())
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                            ui.label(
                                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                    .size(10.0)
                                    .color(Color32::from_rgb(100, 116, 139)),
                            );
                        });
                    },
                );

                ui.add_space(14.0);
                let (sep_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .rect_filled(sep_rect, 0.0, Color32::from_rgb(28, 38, 52));
                ui.add_space(12.0);

                // Vertical Navigation Items with crisp vector icons
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::ProxyUnlock,
                    NavIcon::Shield,
                    tr(lang, "tab_proxy_unlock"),
                    rtl,
                );
                ui.add_space(4.0);
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::Servers,
                    NavIcon::Globe,
                    tr(lang, "tab_servers"),
                    rtl,
                );
                ui.add_space(4.0);
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::VpnSettings,
                    NavIcon::Sliders,
                    tr(lang, "tab_vpn_settings"),
                    rtl,
                );
                ui.add_space(4.0);
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::ClassicUnlocker,
                    NavIcon::Key,
                    tr(lang, "tab_classic"),
                    rtl,
                );
                ui.add_space(4.0);
                sidebar_nav_item(
                    ui,
                    &mut self.tab,
                    ActiveTab::About,
                    NavIcon::Info,
                    tr(lang, "tab_about"),
                    rtl,
                );

                // Compact Footer
                let bottom_align = if rtl {
                    egui::Align::RIGHT
                } else {
                    egui::Align::LEFT
                };
                ui.with_layout(egui::Layout::bottom_up(bottom_align), |ui| {
                    ui.label(
                        RichText::new(tr(lang, "author_footer"))
                            .size(10.5)
                            .color(Color32::from_rgb(100, 116, 139)),
                    );
                    ui.add_space(8.0);

                    let lang_btn = egui::Button::new(
                        RichText::new(tr(lang, "lang_switch"))
                            .size(11.5)
                            .color(Color32::from_rgb(203, 213, 225)),
                    )
                    .fill(Color32::from_rgb(20, 27, 38))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(38, 49, 66)))
                    .corner_radius(10.0)
                    .min_size(egui::vec2(ui.available_width(), 32.0));
                    if ui.add(lang_btn).clicked() {
                        self.lang = self.lang.toggle();
                    }
                    ui.add_space(6.0);
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(14, 19, 27))
                    .inner_margin(20.0),
            )
            .show(ui, |ui| {
                if self.update_available && self.tab != ActiveTab::About {
                    let banner_layout = if lang.is_rtl() {
                        egui::Layout::right_to_left(egui::Align::Center)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Center)
                    };
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(62, 232, 181, 22))
                        .stroke(egui::Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(62, 232, 181, 75),
                        ))
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), 24.0),
                                banner_layout,
                                |ui| {
                                    ui.label(
                                        RichText::new(tr(lang, "update_available_banner"))
                                            .size(12.5)
                                            .strong()
                                            .color(Color32::from_rgb(110, 231, 183)),
                                    );
                                    let btn_layout = if lang.is_rtl() {
                                        egui::Layout::left_to_right(egui::Align::Center)
                                    } else {
                                        egui::Layout::right_to_left(egui::Align::Center)
                                    };
                                    ui.with_layout(btn_layout, |ui| {
                                        let btn = egui::Button::new(
                                            RichText::new(tr(lang, "btn_view_update"))
                                                .size(11.5)
                                                .strong()
                                                .color(Color32::from_rgb(9, 19, 24)),
                                        )
                                        .fill(Color32::from_rgb(62, 232, 181))
                                        .stroke(egui::Stroke::NONE)
                                        .corner_radius(8.0);
                                        if ui.add(btn).clicked() {
                                            self.tab = ActiveTab::About;
                                        }
                                    });
                                },
                            );
                        });
                    ui.add_space(10.0);
                }
                match self.tab {
                    ActiveTab::ProxyUnlock => proxy_unlock_tab::render(ui, self, lang),
                    ActiveTab::Servers => proxy_unlock_tab::render_servers_tab(ui, self, lang),
                    ActiveTab::VpnSettings => vpn_settings_tab::render(ui, self, lang),
                    ActiveTab::ClassicUnlocker => classic_unlocker_tab::render(ui, self, lang),
                    ActiveTab::About => about_tab::render(ui, self, lang),
                }
            });

        if self.show_close_prompt {
            render_close_prompt(&ctx, self, lang);
        }
        if self.show_signin_modal {
            vpn_settings_tab::render_signin_modal(&ctx, self, lang);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.worker.send(Cmd::Set(ag_unlocker::ops::Cap::OwnProxy, false));
        self.vpn_process.stop_if_owned(&self.vpn_client);
    }
}

fn render_close_prompt(ctx: &egui::Context, state: &mut AppState, lang: Lang) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.show_close_prompt = false;
        return;
    }

    let screen_rect = ctx.content_rect();
    let vpn_up = state
        .vpn_status
        .as_ref()
        .map(|s| s.is_running())
        .unwrap_or(false);
    let rtl = lang.is_rtl();

    // Dimmed modal backdrop that captures clicks to dismiss
    egui::Area::new(egui::Id::new("close_prompt_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_response(screen_rect.size(), egui::Sense::click());
            ui.painter().rect_filled(
                screen_rect,
                0.0,
                Color32::from_rgba_unmultiplied(7, 10, 16, 185),
            );
            if resp.clicked() {
                state.show_close_prompt = false;
            }
        });

    // Centered sleek borderless modal card
    egui::Area::new(egui::Id::new("close_prompt_card"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(19, 25, 36))
                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(44, 56, 76)))
                .corner_radius(18.0)
                .inner_margin(egui::Margin::symmetric(26, 24))
                .shadow(egui::Shadow {
                    offset: [0, 16],
                    blur: 40,
                    spread: 0,
                    color: Color32::from_rgba_unmultiplied(0, 0, 0, 165),
                })
                .show(ui, |ui| {
                    ui.set_width(356.0);
                    ui.vertical_centered(|ui| {
                        // Subtle emerald icon badge with custom minimize-to-tray glyph
                        let (icon_rect, _) =
                            ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
                        let c = icon_rect.center();
                        ui.painter().circle_filled(
                            c,
                            26.0,
                            Color32::from_rgba_unmultiplied(62, 232, 181, 24),
                        );
                        ui.painter().circle_stroke(
                            c,
                            26.0,
                            egui::Stroke::new(
                                1.2,
                                Color32::from_rgba_unmultiplied(62, 232, 181, 75),
                            ),
                        );
                        let icon_col = Color32::from_rgb(62, 232, 181);
                        let stroke = egui::Stroke::new(2.2, icon_col);
                        // Crisp X (close) icon
                        ui.painter().line_segment(
                            [c + egui::vec2(-7.0, -7.0), c + egui::vec2(7.0, 7.0)],
                            stroke,
                        );
                        ui.painter().line_segment(
                            [c + egui::vec2(7.0, -7.0), c + egui::vec2(-7.0, 7.0)],
                            stroke,
                        );

                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(tr(lang, "close_prompt_title"))
                                .family(title_font())
                                .size(19.5)
                                .strong()
                                .color(Color32::from_rgb(241, 245, 249)),
                        );

                        ui.add_space(6.0);
                        for line in tr(lang, "close_prompt_msg").lines() {
                            ui.label(
                                RichText::new(line)
                                    .size(12.5)
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                        }

                        ui.add_space(20.0);

                        // Primary full-width button: Minimize to Background (with active-VPN subtitle inside)
                        let btn_h = if vpn_up { 54.0 } else { 42.0 };
                        let (btn_rect, btn_resp) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), btn_h),
                            egui::Sense::click(),
                        );
                        let btn_fill = if btn_resp.hovered() {
                            Color32::from_rgb(82, 240, 193)
                        } else {
                            Color32::from_rgb(62, 232, 181)
                        };
                        ui.painter().rect_filled(btn_rect, 12.0, btn_fill);
                        if vpn_up {
                            ui.painter().text(
                                btn_rect.center() + egui::vec2(0.0, -9.0),
                                egui::Align2::CENTER_CENTER,
                                tr(lang, "close_prompt_minimize"),
                                egui::FontId::proportional(13.5),
                                Color32::from_rgb(9, 19, 24),
                            );
                            ui.painter().text(
                                btn_rect.center() + egui::vec2(0.0, 10.0),
                                egui::Align2::CENTER_CENTER,
                                tr(lang, "close_prompt_vpn_on"),
                                egui::FontId::proportional(11.0),
                                Color32::from_rgba_unmultiplied(9, 19, 24, 190),
                            );
                        } else {
                            ui.painter().text(
                                btn_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                tr(lang, "close_prompt_minimize"),
                                egui::FontId::proportional(13.5),
                                Color32::from_rgb(9, 19, 24),
                            );
                        }
                        if btn_resp.clicked() {
                            state.show_close_prompt = false;
                            if state.tray_rx.is_some() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                            } else {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                            }
                        }

                        ui.add_space(10.0);

                        // Secondary row: Cancel & Quit side-by-side
                        let gap = 10.0;
                        let half_w = (ui.available_width() - gap) * 0.5;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            let cancel_btn = egui::Button::new(
                                RichText::new(tr(lang, "close_prompt_cancel"))
                                    .size(12.5)
                                    .color(Color32::from_rgb(203, 213, 225)),
                            )
                            .fill(Color32::from_rgb(28, 36, 50))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(48, 60, 80)))
                            .corner_radius(10.0)
                            .min_size(egui::vec2(half_w, 38.0));

                            let quit_btn = egui::Button::new(
                                RichText::new(tr(lang, "close_prompt_quit"))
                                    .size(12.5)
                                    .color(Color32::from_rgb(252, 165, 165)),
                            )
                            .fill(Color32::from_rgb(42, 22, 28))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(108, 42, 52)))
                            .corner_radius(10.0)
                            .min_size(egui::vec2(half_w, 38.0));

                            if rtl {
                                if ui.add(quit_btn).clicked() {
                                    state.show_close_prompt = false;
                                    state.force_quit = true;
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                                if ui.add(cancel_btn).clicked() {
                                    state.show_close_prompt = false;
                                }
                            } else {
                                if ui.add(cancel_btn).clicked() {
                                    state.show_close_prompt = false;
                                }
                                if ui.add(quit_btn).clicked() {
                                    state.show_close_prompt = false;
                                    state.force_quit = true;
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                        });
                    });
                });
        });
}

#[derive(Clone, Copy)]
enum NavIcon {
    Shield,
    Globe,
    Sliders,
    Key,
    Info,
}

fn draw_nav_icon(painter: &egui::Painter, center: egui::Pos2, icon: NavIcon, color: Color32) {
    let stroke = egui::Stroke::new(1.7, color);
    match icon {
        NavIcon::Globe => {
            let r = 7.0;
            painter.circle_stroke(center, r, stroke);
            painter.line_segment(
                [egui::pos2(center.x - r, center.y), egui::pos2(center.x + r, center.y)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(center.x, center.y - r), egui::pos2(center.x, center.y + r)],
                stroke,
            );
        }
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
        Color32::from_rgb(20, 26, 37)
    } else {
        Color32::from_rgb(15, 20, 29)
    };
    let border = egui::Stroke::new(1.0, Color32::TRANSPARENT);
    let text_col = if selected {
        Color32::from_rgb(56, 189, 248)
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
    let join_arr = |v: Option<&Value>| -> String {
        v.and_then(|a| a.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default()
    };

    if let Some(p) = cfg.get("proxy") {
        if let Some(s) = p.get("listen").and_then(|v| v.as_str()) {
            e.proxy_listen = s.to_string();
        }
        if let Some(s) = p.get("username").and_then(|v| v.as_str()) {
            e.proxy_username = s.to_string();
        }
        if let Some(s) = p.get("password").and_then(|v| v.as_str()) {
            e.proxy_password = s.to_string();
        }
        if let Some(s) = p.get("server").and_then(|v| v.as_str()) {
            e.proxy_server = s.to_string();
        }
        if let Some(s) = p.get("transport").and_then(|v| v.as_str()) {
            e.transport = s.to_string();
        }
        if let Some(s) = p.get("ip_version").and_then(|v| v.as_str()) {
            e.ip_version = s.to_string();
        }
        if let Some(n) = p.get("upstream_connections").and_then(|v| v.as_u64()) {
            e.upstream_connections = n.to_string();
        }
        if let Some(n) = p.get("max_connections").and_then(|v| v.as_u64()) {
            e.max_connections = n.to_string();
        }
        if let Some(s) = p.get("idle_sleep").and_then(|v| v.as_str()) {
            e.idle_sleep = s.to_string();
        }
    }
    if let Some(a) = cfg.get("accounts") {
        if let Some(n) = a.get("switch_threshold_percent").and_then(|v| v.as_u64()) {
            e.switch_threshold_percent = n.to_string();
        }
    }
    if let Some(n) = cfg.get("network") {
        if let Some(s) = n.get("api_relay").and_then(|v| v.as_str()) {
            e.api_relay = s.to_string();
        }
        if let Some(b) = n.get("api_relay_enabled").and_then(|v| v.as_bool()) {
            e.api_relay_enabled = b;
        }
        if let Some(b) = n.get("shared_relay_enabled").and_then(|v| v.as_bool()) {
            e.shared_relay_enabled = b;
        }
        if let Some(s) = n.get("api_relay_ech").and_then(|v| v.as_str()) {
            e.api_relay_ech = s.to_string();
        }
        if let Some(s) = n.get("api_relay_ech_config").and_then(|v| v.as_str()) {
            e.api_relay_ech_config = s.to_string();
        }
        if let Some(s) = n.get("guardian_endpoint").and_then(|v| v.as_str()) {
            e.guardian_endpoint = s.to_string();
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
        if let Some(s) = n.get("upstream_proxy_username").and_then(|v| v.as_str()) {
            e.upstream_proxy_username = s.to_string();
        }
        if let Some(s) = n.get("upstream_proxy_password").and_then(|v| v.as_str()) {
            e.upstream_proxy_password = s.to_string();
        }
    }
    if let Some(d) = cfg.get("dns") {
        let s = join_arr(d.get("servers"));
        if !s.is_empty() {
            e.dns_servers = s;
        }
        if let Some(b) = d.get("fallback_to_system").and_then(|v| v.as_bool()) {
            e.dns_fallback = b;
        }
    }
    if let Some(r) = cfg.get("routing") {
        if let Some(b) = r.get("enabled").and_then(|v| v.as_bool()) {
            e.routing_enabled = b;
        }
        if let Some(s) = r.get("region").and_then(|v| v.as_str()) {
            if !s.trim().is_empty() {
                e.routing_region = s.to_string();
            }
        }
        let direct = join_arr(r.get("direct"));
        e.routing_direct = if direct.trim().is_empty() {
            crate::vpn_process::default_ir_direct_rules_text()
        } else {
            direct
        };
        e.routing_block = join_arr(r.get("block"));
        e.routing_proxy = join_arr(r.get("proxy"));
    }
    if let Some(l) = cfg.get("logging") {
        if let Some(b) = l.get("verbose").and_then(|v| v.as_bool()) {
            e.verbose_logging = b;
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
        "vazirmatn".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/Vazirmatn-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "notosans".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/NotoSans.ttf"
        ))),
    );

    // Body text: Vazirmatn (native Persian RTL shaping + crisp English digits 0-9)
    let prop = fonts.families.entry(egui::FontFamily::Proportional).or_default();
    prop.insert(0, "notosans".to_string());
    prop.insert(0, "vazirmatn".to_string());

    // Titles: Vazirmatn + NotoSans fallback (avoids FaNum digits & keeps RTL shaping intact)
    fonts.families.insert(
        egui::FontFamily::Name("btitr".into()),
        vec![
            "vazirmatn".to_string(),
            "notosans".to_string(),
        ],
    );

    ctx.set_fonts(fonts);
}

fn poll_signin_until_ready(
    client: &VpnClient,
    initial: Result<Value, String>,
    tx: &Sender<BgResult>,
) {
    let mut view = match initial {
        Ok(v) => v,
        Err(e) => {
            let _ = tx.send(BgResult::SignIn(Err(e)));
            return;
        }
    };
    let _ = tx.send(BgResult::SignIn(Ok(view.clone())));

    let start = Instant::now();
    loop {
        let step = view.get("step").and_then(|x| x.as_str()).unwrap_or("");
        if !matches!(step, "working" | "need_email_link")
            || start.elapsed() >= Duration::from_secs(120)
        {
            break;
        }
        let Some(sid) = view
            .get("id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
        else {
            break;
        };
        thread::sleep(Duration::from_millis(900));
        match client.get_signin_status(&sid) {
            Ok(next) => {
                if next.get("step") != view.get("step")
                    || next.get("message") != view.get("message")
                    || next.get("error") != view.get("error")
                    || next.get("captcha") != view.get("captcha")
                {
                    let _ = tx.send(BgResult::SignIn(Ok(next.clone())));
                }
                view = next;
            }
            Err(e) => {
                let _ = tx.send(BgResult::SignIn(Err(e)));
                return;
            }
        }
    }
}

fn decode_data_url_image(data_url: &str) -> Option<(&'static str, Vec<u8>)> {
    let rest = data_url.strip_prefix("data:image/")?;
    let (mime_part, b64) = rest.split_once(";base64,")?;
    let mime_sub = mime_part.split(';').next().unwrap_or(mime_part);
    let ext = match mime_sub {
        "jpeg" | "jpg" => "jpg",
        "webp" => "webp",
        "gif" => "gif",
        "svg+xml" => "svg",
        _ => "png",
    };
    let bytes = decode_base64(b64)?;
    Some((ext, bytes))
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks_exact(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3])?;
                out.push((c << 6) | d);
            }
        }
    }
    Some(out)
}
