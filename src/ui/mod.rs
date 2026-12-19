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

use crate::i18n::{tr, Lang};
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
    pub bg_tx: Sender<BgResult>,
    pub bg_rx: Receiver<BgResult>,

    pub orchestrator_rx: Option<Receiver<OrchestratorEvent>>,
    pub orchestrator_progress: Option<String>,
    pub last_error: Option<String>,
    pub last_poll: Instant,
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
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
            bg_tx,
            bg_rx,
            orchestrator_rx: None,
            orchestrator_progress: None,
            last_error: None,
            last_poll: Instant::now() - Duration::from_secs(10),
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
        egui::Panel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(13, 17, 23))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(30, 41, 59)))
                    .inner_margin(egui::Margin::symmetric(18, 12)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(tr(lang, "app_title"))
                                .size(19.0)
                                .strong()
                                .color(Color32::from_rgb(56, 189, 248)),
                        );
                        ui.label(
                            RichText::new(tr(lang, "app_subtitle"))
                                .size(11.0)
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
                    ui.add_space(14.0);
                    tab_pill(ui, &mut self.tab, ActiveTab::ProxyUnlock, tr(lang, "tab_proxy_unlock"));
                    tab_pill(ui, &mut self.tab, ActiveTab::VpnSettings, tr(lang, "tab_vpn_settings"));
                    tab_pill(ui, &mut self.tab, ActiveTab::ClassicUnlocker, tr(lang, "tab_classic"));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let lang_btn = egui::Button::new(
                            RichText::new(self.lang.label())
                                .strong()
                                .color(Color32::from_rgb(226, 232, 240)),
                        )
                        .fill(Color32::from_rgb(30, 41, 59))
                        .corner_radius(8.0);
                        if ui.add(lang_btn).clicked() {
                            self.lang = self.lang.toggle();
                        }
                    });
                });
            });

        egui::Panel::bottom("footer_bar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(13, 17, 23))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(30, 41, 59)))
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "author_footer"))
                            .size(12.0)
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(15, 20, 28))
                    .inner_margin(16.0),
            )
            .show(ui, |ui| match self.tab {
                ActiveTab::ProxyUnlock => proxy_unlock_tab::render(ui, self, lang),
                ActiveTab::VpnSettings => vpn_settings_tab::render(ui, self, lang),
                ActiveTab::ClassicUnlocker => classic_unlocker_tab::render(ui, self, lang),
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.vpn_process.stop_if_owned(&self.vpn_client);
    }
}

fn tab_pill(ui: &mut egui::Ui, current: &mut ActiveTab, target: ActiveTab, label: &str) {
    let selected = *current == target;
    let fill = if selected {
        Color32::from_rgb(14, 116, 144)
    } else {
        Color32::from_rgb(24, 31, 43)
    };
    let text_col = if selected {
        Color32::WHITE
    } else {
        Color32::from_rgb(148, 163, 184)
    };
    let btn = egui::Button::new(RichText::new(label).size(13.5).strong().color(text_col))
        .fill(fill)
        .corner_radius(8.0)
        .min_size(egui::vec2(0.0, 32.0));
    if ui.add(btn).clicked() {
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
    let candidates = [
        "/usr/share/fonts/truetype/vazirmatn/Vazirmatn-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansArabic-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "persian_fallback".to_string(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "persian_fallback".to_string());
            break;
        }
    }
    ctx.set_fonts(fonts);
}
