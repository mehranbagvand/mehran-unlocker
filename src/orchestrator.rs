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
    pub already_patched: bool,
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
                    "VPN core did not respond on 127.0.0.1:10821".to_string(),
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
        let mode_str = match params.mode {
            NetworkMode::SystemProxy => "set",
            NetworkMode::Tun => "tun",
            NetworkMode::LocalProxyOnly => "clear",
        };
        if let Err(e) = client.set_system_proxy_mode(mode_str) {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }

        let _ = tx.send(OrchestratorEvent::Progress("step_start_vpn".to_string()));
        if let Err(e) = client.set_power(true) {
            let _ = client.set_system_proxy_mode("clear");
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }

        let mut proxy_addr = crate::vpn_process::VPN_PROXY_ADDR.to_string();
        let mut is_running = false;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            if let Ok(st) = client.get_status() {
                proxy_addr = st.proxy_addr();
                if st.is_running() {
                    is_running = true;
                    break;
                }
            }
            thread::sleep(Duration::from_millis(300));
        }

        if !is_running {
            let _ = client.set_power(false);
            let _ = client.set_system_proxy_mode("clear");
            let _ = tx.send(OrchestratorEvent::Finished(Err(
                "VPN core did not reach running state in time; proxy was cleared.".to_string(),
            )));
            return;
        }

        if params.enable_sign_in_unlock && !params.already_patched {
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
        let clear_res = client.set_system_proxy_mode("clear");
        let power_res = client.set_power(false);

        // Wait briefly for VPN core to actually stop so an immediate reconnect doesn't race.
        let stop_deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < stop_deadline {
            match client.get_status() {
                Ok(st) if !st.is_running() => break,
                Err(_) => break,
                _ => thread::sleep(Duration::from_millis(200)),
            }
        }

        worker.send(Cmd::RefreshSystem);
        if let Err(e) = power_res {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }
        if let Err(e) = clear_res {
            let _ = tx.send(OrchestratorEvent::Finished(Err(format!(
                "Failed to clear system proxy: {e}"
            ))));
            return;
        }
        let _ = tx.send(OrchestratorEvent::Finished(Ok("disconnected".to_string())));
    });
    rx
}

fn wait_for_stop(client: &VpnClient, max_wait: Duration) {
    let deadline = Instant::now() + max_wait;
    while Instant::now() < deadline {
        match client.get_status() {
            Ok(st) if !st.is_running() => break,
            Err(_) => break,
            _ => thread::sleep(Duration::from_millis(200)),
        }
    }
}

pub fn spawn_switch_location(client: VpnClient, code: String) -> Receiver<OrchestratorEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(OrchestratorEvent::Progress("step_select_location".to_string()));
        if let Err(e) = client.set_location(&code) {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }
        let _ = tx.send(OrchestratorEvent::Progress("step_start_vpn".to_string()));
        let _ = client.set_power(false);
        wait_for_stop(&client, Duration::from_secs(4));
        if let Err(e) = client.set_power(true) {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(12) {
            if let Ok(st) = client.get_status() {
                if st.is_running() {
                    break;
                }
            }
            thread::sleep(Duration::from_millis(300));
        }
        let _ = tx.send(OrchestratorEvent::Finished(Ok("switched_location".to_string())));
    });
    rx
}

pub fn spawn_switch_mode(client: VpnClient, mode: NetworkMode) -> Receiver<OrchestratorEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(OrchestratorEvent::Progress("step_start_vpn".to_string()));
        // Stop the old instance FIRST and wait until it finishes clearing the
        // previous system proxy, otherwise a late "system proxy cleared" wipes
        // out the newly applied mode.
        let _ = client.set_power(false);
        wait_for_stop(&client, Duration::from_secs(4));

        let _ = tx.send(OrchestratorEvent::Progress("step_apply_mode".to_string()));
        let mode_str = match mode {
            NetworkMode::SystemProxy => "set",
            NetworkMode::Tun => "tun",
            NetworkMode::LocalProxyOnly => "clear",
        };
        if let Err(e) = client.set_system_proxy_mode(mode_str) {
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }
        if let Err(e) = client.set_power(true) {
            let _ = client.set_system_proxy_mode("clear");
            let _ = tx.send(OrchestratorEvent::Finished(Err(e)));
            return;
        }
        let mut is_running = false;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(12) {
            if let Ok(st) = client.get_status() {
                if st.is_running() {
                    is_running = true;
                    break;
                }
            }
            thread::sleep(Duration::from_millis(300));
        }
        if !is_running {
            let _ = client.set_power(false);
            let _ = client.set_system_proxy_mode("clear");
            let _ = tx.send(OrchestratorEvent::Finished(Err(
                "Failed to restart VPN in the selected mode; proxy was cleared.".to_string(),
            )));
            return;
        }
        let _ = tx.send(OrchestratorEvent::Finished(Ok("switched".to_string())));
    });
    rx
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
