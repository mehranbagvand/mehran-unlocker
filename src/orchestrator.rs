use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ag_unlocker::ops::{Cap, Cmd, Worker};

use crate::vpn_client::VpnClient;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkMode {
    SystemProxy,
    Tun,
    LocalProxyOnly,
}

#[derive(Debug, Clone)]
pub enum OrchestratorEvent {
    Progress(String),
    Finished(Result<String, String>),
}

pub struct ConnectParams {
    pub auto_location: bool,
    pub location_code: String,
    pub mode: NetworkMode,
    pub enable_unlocker_proxy: bool,
    pub enable_sign_in_unlock: bool,
}

pub fn spawn_connect_and_unlock(
    client: VpnClient,
    worker: Arc<Worker>,
    params: ConnectParams,
) -> Receiver<OrchestratorEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(OrchestratorEvent::Progress("step_wait_core".to_string()));
        let deadline = Instant::now() + Duration::from_secs(6);
        while !client.is_alive() {
            if Instant::now() >= deadline {
                let _ = tx.send(OrchestratorEvent::Finished(Err(
                    "VPN core did not respond on 127.0.0.1:10820".to_string(),
                )));
                return;
            }
            thread::sleep(Duration::from_millis(200));
        }

        let target_loc = if params.auto_location || params.location_code.trim().is_empty() {
            "REC".to_string()
        } else {
            params.location_code.clone()
        };
        let _ = tx.send(OrchestratorEvent::Progress("step_select_location".to_string()));
        if let Err(e) = client.set_location(&target_loc) {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }

        let _ = tx.send(OrchestratorEvent::Progress("step_apply_mode".to_string()));
        match params.mode {
            NetworkMode::SystemProxy => {
                let _ = set_tun_enabled(&client, false);
                if let Err(e) = client.set_system_proxy(true) {
                    let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
                    return;
                }
            }
            NetworkMode::Tun => {
                let _ = client.set_system_proxy(false);
                if let Err(e) = set_tun_enabled(&client, true) {
                    let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
                    return;
                }
            }
            NetworkMode::LocalProxyOnly => {
                let _ = set_tun_enabled(&client, false);
                let _ = client.set_system_proxy(false);
            }
        }

        let _ = tx.send(OrchestratorEvent::Progress("step_start_vpn".to_string()));
        if let Err(e) = client.set_power(true) {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }

        let mut proxy_addr = "127.0.0.1:10808".to_string();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            if let Ok(st) = client.get_status() {
                proxy_addr = st.proxy_addr();
                if st.is_running() {
                    break;
                }
            }
            thread::sleep(Duration::from_millis(300));
        }

        if params.enable_sign_in_unlock {
            let _ = tx.send(OrchestratorEvent::Progress("step_unlock_signin".to_string()));
            worker.send(Cmd::Set(Cap::ClientPatch, true));
        }

        if params.enable_unlocker_proxy {
            let _ = tx.send(OrchestratorEvent::Progress("step_bind_proxy".to_string()));
            worker.send(Cmd::SetOwnProxy {
                text: format!("http://{proxy_addr}"),
                enable: true,
            });
        }

        worker.send(Cmd::RefreshSystem);
        let _ = tx.send(OrchestratorEvent::Finished(Ok(proxy_addr)));
    });
    rx
}

pub fn spawn_disconnect(
    client: VpnClient,
    worker: Arc<Worker>,
    disable_sign_in_unlock: bool,
) -> Receiver<OrchestratorEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(OrchestratorEvent::Progress("step_disconnecting".to_string()));
        worker.send(Cmd::Set(Cap::OwnProxy, false));
        if disable_sign_in_unlock {
            worker.send(Cmd::Set(Cap::ClientPatch, false));
        }
        let _ = client.set_system_proxy(false);
        let _ = set_tun_enabled(&client, false);
        if let Err(e) = client.set_power(false) {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }
        worker.send(Cmd::RefreshSystem);
        let _ = tx.send(OrchestratorEvent::Finished(Ok("disconnected".to_string())));
    });
    rx
}

fn set_tun_enabled(client: &VpnClient, enabled: bool) -> Result<(), String> {
    let settings = client.get_settings()?;
    let Some(mut cfg) = settings.get("config").cloned() else {
        return Ok(());
    };
    let current = cfg
        .get("tun")
        .and_then(|t| t.get("enabled"))
        .and_then(|b| b.as_bool())
        .unwrap_or(false);
    if current == enabled {
        return Ok(());
    }
    if let Some(obj) = cfg.as_object_mut() {
        let tun_entry = obj
            .entry("tun")
            .or_insert_with(|| serde_json::json!({}));
        if let Some(tun_obj) = tun_entry.as_object_mut() {
            tun_obj.insert("enabled".to_string(), serde_json::Value::Bool(enabled));
        }
    }
    client.put_settings(cfg)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_mode_variants_distinct() {
        assert_ne!(NetworkMode::SystemProxy, NetworkMode::Tun);
        assert_ne!(NetworkMode::Tun, NetworkMode::LocalProxyOnly);
    }
}
