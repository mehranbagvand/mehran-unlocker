use std::env;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use crate::vpn_client::VpnClient;

pub struct VpnProcess {
    child: Option<Child>,
    pub data_dir: PathBuf,
    pub core_bin: Option<PathBuf>,
    pub owns_process: bool,
}

impl VpnProcess {
    pub fn discover() -> Self {
        let data_dir = resolve_data_dir();
        let core_bin = resolve_core_bin();
        Self {
            child: None,
            data_dir,
            core_bin,
            owns_process: false,
        }
    }

    /// Ensures the VPN core daemon is reachable on `127.0.0.1:10820`.
    /// If an instance is already running, attaches to it without spawning a duplicate.
    pub fn ensure_running(&mut self, client: &VpnClient) -> Result<(), String> {
        if client.is_alive() {
            return Ok(());
        }
        if let Some(child) = &mut self.child {
            if let Ok(None) = child.try_wait() {
                return Ok(());
            }
            self.child = None;
            self.owns_process = false;
        }
        let bin = self.core_bin.as_ref().ok_or_else(|| {
            "VPN core binary not found (expected upstream/vpn-core/core/arman-vpn-core)".to_string()
        })?;
        let _ = std::fs::create_dir_all(&self.data_dir);
        let child = Command::new(bin)
            .arg("-app")
            .arg("-data-dir")
            .arg(&self.data_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to start VPN core: {e}"))?;
        self.child = Some(child);
        self.owns_process = true;
        Ok(())
    }

    pub fn stop_if_owned(&mut self, client: &VpnClient) {
        if !self.owns_process {
            return;
        }
        let _ = client.app_exit();
        if let Some(mut child) = self.child.take() {
            let _ = child.wait();
        }
        self.owns_process = false;
    }
}

impl Drop for VpnProcess {
    fn drop(&mut self) {
        if self.owns_process {
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

pub fn resolve_data_dir() -> PathBuf {
    if let Ok(dir) = env::var("MEHRAN_UNLOCKER_VPN_DATA") {
        let p = PathBuf::from(dir);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let existing = PathBuf::from(&home).join(".local/share/arman-vpn");
    if existing.join("config.json").exists() || existing.join("local-api.token").exists() {
        return existing;
    }
    PathBuf::from(&home).join(".local/share/mehran-unlocker/vpn-data")
}

pub fn resolve_core_bin() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("core/arman-vpn-core"));
            candidates.push(dir.join("vpn-core/core/arman-vpn-core"));
        }
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("upstream/vpn-core/core/arman-vpn-core"));
        candidates.push(cwd.join("core/arman-vpn-core"));
    }
    let home = env::var("HOME").unwrap_or_default();
    if !home.is_empty() {
        candidates.push(Path::new(&home).join(".local/share/mehran-unlocker/core/arman-vpn-core"));
        candidates.push(Path::new(&home).join("Downloads/mehran-unlocker/upstream/vpn-core/core/arman-vpn-core"));
    }
    candidates.into_iter().find(|p| p.is_file())
}
