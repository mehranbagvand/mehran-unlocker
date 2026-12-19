use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use serde_json::json;

use crate::vpn_client::VpnClient;

pub const VPN_API_ADDR: &str = "127.0.0.1:10821";
pub const VPN_PROXY_ADDR: &str = "127.0.0.1:10809";

pub struct VpnProcess {
    child: Option<Child>,
    pub data_dir: PathBuf,
    pub core_bin: Option<PathBuf>,
    pub owns_process: bool,
}

impl VpnProcess {
    pub fn discover() -> Self {
        let data_dir = resolve_data_dir();
        prepare_isolated_data_dir(&data_dir);
        let core_bin = resolve_core_bin();
        Self {
            child: None,
            data_dir,
            core_bin,
            owns_process: false,
        }
    }

    /// Ensures Mehran Unlocker's own isolated VPN core daemon is running on `127.0.0.1:10821`.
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
            "VPN core binary not found in ~/.local/share/mehran-unlocker/core/".to_string()
        })?;
        prepare_isolated_data_dir(&self.data_dir);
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
    PathBuf::from(&home).join(".local/share/mehran-unlocker/vpn-data")
}

/// Prepares an isolated `vpn-data` directory for Mehran Unlocker so it never
/// depends on or conflicts with any external VPN app.
fn prepare_isolated_data_dir(data_dir: &Path) {
    let _ = fs::create_dir_all(data_dir);
    let cfg_path = data_dir.join("config.json");

    // One-time import of existing accounts/servers if vpn-data is brand new
    if !cfg_path.exists() {
        let home = env::var("HOME").unwrap_or_default();
        if !home.is_empty() {
            let legacy = PathBuf::from(&home).join(".local/share/arman-vpn");
            if legacy.is_dir() {
                for name in ["config.json", "servers.json", "selection.json"] {
                    let src = legacy.join(name);
                    if src.is_file() {
                        let _ = fs::copy(&src, data_dir.join(name));
                    }
                }
                for dir_name in ["accounts", "routing", "warp"] {
                    let src_dir = legacy.join(dir_name);
                    if src_dir.is_dir() {
                        let _ = copy_dir_recursive(&src_dir, &data_dir.join(dir_name));
                    }
                }
            }
        }
    }

    // Ensure dedicated ports (10821 API, 10809 proxy) so there is zero port conflict
    let mut cfg: serde_json::Value = fs::read_to_string(&cfg_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({ "version": 2 }));

    if let Some(obj) = cfg.as_object_mut() {
        let dash = obj.entry("dashboard").or_insert_with(|| json!({}));
        if let Some(d) = dash.as_object_mut() {
            d.insert("enabled".to_string(), json!(true));
            d.insert("listen".to_string(), json!(VPN_API_ADDR));
        }
        let proxy = obj.entry("proxy").or_insert_with(|| json!({}));
        if let Some(p) = proxy.as_object_mut() {
            let cur = p.get("listen").and_then(|v| v.as_str()).unwrap_or("");
            if cur.is_empty() || cur == "127.0.0.1:10808" {
                p.insert("listen".to_string(), json!(VPN_PROXY_ADDR));
            }
        }
    }
    if let Ok(pretty) = serde_json::to_string_pretty(&cfg) {
        let _ = fs::write(&cfg_path, pretty);
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &to)?;
        } else if ty.is_file() {
            let _ = fs::copy(entry.path(), to);
        }
    }
    Ok(())
}

pub fn resolve_core_bin() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("core/arman-vpn-core"));
            candidates.push(dir.join("vpn-core/core/arman-vpn-core"));
        }
    }
    let home = env::var("HOME").unwrap_or_default();
    if !home.is_empty() {
        candidates.push(Path::new(&home).join(".local/share/mehran-unlocker/core/arman-vpn-core"));
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("upstream/vpn-core/core/arman-vpn-core"));
        candidates.push(cwd.join("core/arman-vpn-core"));
    }
    candidates.into_iter().find(|p| p.is_file())
}
