use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct VpnStateInfo {
    #[serde(default, deserialize_with = "null_default")]
    pub phase: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub message: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub since: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct VpnProxyInfo {
    #[serde(default, deserialize_with = "null_default")]
    pub listen: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub upstream: String,
    #[serde(default, deserialize_with = "null_default")]
    pub country_code: String,
    #[serde(default, deserialize_with = "null_default")]
    pub country_name: String,
    #[serde(default, deserialize_with = "null_default")]
    pub city_name: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub transport: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub login_required: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ExitInfo {
    #[serde(default, deserialize_with = "null_default")]
    pub ipv4: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub ipv6: String,
    #[serde(default, deserialize_with = "null_default")]
    pub country_code: String,
    #[serde(default, deserialize_with = "null_default")]
    pub country_name: String,
    #[serde(default, deserialize_with = "null_default")]
    pub city: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub network: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct WarpInfo {
    #[serde(default, deserialize_with = "null_default")]
    pub available: bool,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub only: bool,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub on: bool,
    #[serde(default, deserialize_with = "null_default")]
    pub active: bool,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub ready: bool,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub ways: Vec<String>,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub sni_names: Vec<String>,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub gateway: String,
    #[serde(default, deserialize_with = "null_default")]
    pub exit: String,
    #[serde(default, deserialize_with = "null_default")]
    pub colo: String,
    #[serde(default, deserialize_with = "null_default")]
    pub colo_city: String,
    #[serde(default, deserialize_with = "null_default")]
    pub latency: String,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LastTestInfo {
    #[serde(default, deserialize_with = "null_default")]
    pub ok: bool,
    #[serde(default)]
    pub tunnel_ms: Option<i64>,
    #[serde(default)]
    pub response_ms: Option<i64>,
    #[serde(default)]
    pub total_ms: Option<i64>,
}

impl LastTestInfo {
    pub fn ping_ms(&self) -> Option<i64> {
        self.tunnel_ms
            .filter(|&v| v > 0)
            .or_else(|| self.response_ms.filter(|&v| v > 0))
            .or_else(|| self.total_ms.filter(|&v| v > 0))
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct VpnStatus {
    #[serde(default, deserialize_with = "null_default")]
    pub state: VpnStateInfo,
    #[serde(default, deserialize_with = "null_default")]
    pub proxy: VpnProxyInfo,
    #[serde(default, deserialize_with = "null_default")]
    pub selection: String,
    #[serde(default, deserialize_with = "null_default")]
    pub selection_name: String,
    #[serde(default)]
    pub active_account: Value,
    #[serde(default)]
    pub exit: Option<ExitInfo>,
    #[serde(default)]
    pub last_test: Option<LastTestInfo>,
    #[allow(dead_code)]
    #[serde(default)]
    pub warp: Option<WarpInfo>,
    #[allow(dead_code)]
    #[serde(default, deserialize_with = "null_default")]
    pub system_proxy: String,
    #[serde(default, deserialize_with = "null_default")]
    pub system_proxy_supported: bool,
    #[allow(dead_code)]
    #[serde(default)]
    pub tun: Value,
    #[serde(default, deserialize_with = "null_default")]
    pub tun_supported: bool,
    #[allow(dead_code)]
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub traffic: Option<Value>,
}

impl VpnStatus {
    pub fn is_running(&self) -> bool {
        self.state.phase.eq_ignore_ascii_case("running")
            || self.state.phase.eq_ignore_ascii_case("connected")
    }

    pub fn proxy_addr(&self) -> String {
        if self.proxy.listen.trim().is_empty() {
            crate::vpn_process::VPN_PROXY_ADDR.to_string()
        } else {
            self.proxy.listen.clone()
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LocationItem {
    #[serde(default, deserialize_with = "null_default")]
    pub code: String,
    #[serde(default, deserialize_with = "null_default")]
    pub name: String,
    #[serde(default, deserialize_with = "null_default")]
    pub city: String,
    #[serde(default, deserialize_with = "null_default")]
    pub server: String,
    #[serde(default, deserialize_with = "null_default")]
    pub recommended: bool,
    #[serde(default)]
    pub ping_ms: Option<i64>,
    #[serde(default)]
    pub latency_ms: Option<i64>,
    #[serde(default)]
    pub ms: Option<i64>,
}

impl LocationItem {
    pub fn latency(&self) -> Option<i64> {
        self.ping_ms.or(self.latency_ms).or(self.ms)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LocationsResponse {
    #[serde(default)]
    pub locations: Vec<LocationItem>,
    #[allow(dead_code)]
    #[serde(default)]
    pub pinged_at: Option<String>,
    #[allow(dead_code)]
    #[serde(default)]
    pub pinged_through_warp: Option<bool>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RoutingSource {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RoutingInfo {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub direct: Vec<String>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub sources: Vec<RoutingSource>,
    #[serde(default)]
    pub updating: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TunProgram {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AccountItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub quota_unlimited: Option<bool>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AccountsResponse {
    #[serde(default)]
    pub accounts: Vec<AccountItem>,
    #[allow(dead_code)]
    #[serde(default)]
    pub switch_threshold_percent: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct VpnClient {
    pub addr: String,
    pub data_dir: PathBuf,
}

impl VpnClient {
    pub fn new(addr: impl Into<String>, data_dir: PathBuf) -> Self {
        Self {
            addr: addr.into(),
            data_dir,
        }
    }

    fn read_token(&self) -> Option<String> {
        let p = self.data_dir.join("local-api.token");
        fs::read_to_string(p)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    fn request(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        let sock_addr: SocketAddr = self
            .addr
            .parse()
            .map_err(|e| format!("Invalid API address {}: {e}", self.addr))?;
        let mut stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(2))
            .map_err(|e| format!("VPN core unreachable ({}): {e}", self.addr))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(12)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(4)));

        let body_bytes = match body {
            Some(v) => serde_json::to_vec(v).map_err(|e| e.to_string())?,
            None => Vec::new(),
        };

        let req = build_http_request(
            &self.addr,
            method,
            path,
            self.read_token().as_deref(),
            &body_bytes,
        );

        stream
            .write_all(req.as_bytes())
            .map_err(|e| format!("Write error: {e}"))?;
        if !body_bytes.is_empty() {
            stream
                .write_all(&body_bytes)
                .map_err(|e| format!("Body write error: {e}"))?;
        }

        let mut raw = Vec::new();
        stream
            .read_to_end(&mut raw)
            .map_err(|e| format!("Read error: {e}"))?;

        let split = raw
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or_else(|| "Malformed HTTP response".to_string())?;
        let headers = String::from_utf8_lossy(&raw[..split]);
        let status_line = headers.lines().next().unwrap_or("");
        let status_code: u16 = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let mut body_raw = &raw[split + 4..];
        let is_chunked = headers
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked");
        let decoded_chunked;
        if is_chunked {
            decoded_chunked = decode_chunked(body_raw)?;
            body_raw = &decoded_chunked;
        }

        let text = String::from_utf8_lossy(body_raw);
        if !(200..300).contains(&status_code) {
            return Err(format!("HTTP {status_code}: {}", text.trim()));
        }
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|e| format!("JSON parse error: {e}"))
    }

    pub fn is_alive(&self) -> bool {
        let Ok(sock_addr) = self.addr.parse::<SocketAddr>() else {
            return false;
        };
        TcpStream::connect_timeout(&sock_addr, Duration::from_millis(250)).is_ok()
    }

    pub fn get_status(&self) -> Result<VpnStatus, String> {
        let v = self.request("GET", "/api/status", None)?;
        serde_json::from_value(v).map_err(|e| format!("Status parse error: {e}"))
    }

    pub fn set_power(&self, on: bool) -> Result<Value, String> {
        self.request("POST", "/api/power", Some(&json!({ "on": on })))
    }

    pub fn get_locations(&self) -> Result<LocationsResponse, String> {
        let v = self.request("GET", "/api/locations", None)?;
        serde_json::from_value(v).map_err(|e| format!("Locations parse error: {e}"))
    }

    pub fn ping_locations(&self) -> Result<Value, String> {
        self.request("POST", "/api/locations/ping", Some(&json!({})))
    }

    pub fn set_location(&self, code: &str) -> Result<Value, String> {
        let country = if code.eq_ignore_ascii_case("AUTO") || code.trim().is_empty() {
            "REC"
        } else {
            code.trim()
        };
        self.request("POST", "/api/location", Some(&json!({ "country": country })))
    }

    pub fn set_system_proxy_mode(&self, mode: &str) -> Result<Value, String> {
        self.request("POST", "/api/system-proxy", Some(&json!({ "mode": mode })))
    }

    pub fn get_settings(&self) -> Result<Value, String> {
        self.request("GET", "/api/settings", None)
    }

    pub fn put_settings(&self, config: Value) -> Result<Value, String> {
        self.request("PUT", "/api/settings", Some(&json!({ "config": config })))
    }

    pub fn reset_settings(&self) -> Result<Value, String> {
        self.request("POST", "/api/settings/reset", Some(&json!({})))
    }

    pub fn get_routing(&self) -> Result<RoutingInfo, String> {
        let v = self.request("GET", "/api/routing", None)?;
        serde_json::from_value(v).map_err(|e| format!("Routing parse error: {e}"))
    }

    pub fn update_routing(&self) -> Result<Value, String> {
        self.request("POST", "/api/routing/update", Some(&json!({})))
    }

    pub fn get_warp(&self) -> Result<WarpInfo, String> {
        let v = self.request("GET", "/api/warp", None)?;
        serde_json::from_value(v).map_err(|e| format!("WARP parse error: {e}"))
    }

    pub fn test_warp(&self) -> Result<Value, String> {
        self.request("POST", "/api/warp/test", Some(&json!({})))
    }

    pub fn clear_warp(&self) -> Result<Value, String> {
        self.request("POST", "/api/warp/clear", Some(&json!({})))
    }

    pub fn get_tun_programs(&self) -> Result<Vec<TunProgram>, String> {
        let v = self.request("GET", "/api/tun/programs", None)?;
        let list = v.get("programs").cloned().unwrap_or(Value::Array(vec![]));
        serde_json::from_value(list).map_err(|e| format!("TUN programs parse error: {e}"))
    }

    pub fn get_accounts(&self) -> Result<AccountsResponse, String> {
        let v = self.request("GET", "/api/accounts", None)?;
        serde_json::from_value(v).map_err(|e| format!("Accounts parse error: {e}"))
    }

    #[allow(dead_code)]
    pub fn get_usage(&self) -> Result<Value, String> {
        self.request("GET", "/api/usage", None)
    }

    pub fn get_logs(&self) -> Result<Vec<String>, String> {
        let v = self.request("GET", "/api/logs", None)?;
        if let Some(arr) = v.get("lines").and_then(|x| x.as_array()) {
            return Ok(arr
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect());
        }
        if let Some(arr) = v.as_array() {
            return Ok(arr
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect());
        }
        Ok(vec![])
    }

    pub fn test_dns(&self) -> Result<Value, String> {
        self.request(
            "POST",
            "/api/dns/test",
            Some(&json!({ "servers": ["https://1.1.1.1/dns-query", "https://8.8.8.8/dns-query"] })),
        )
    }

    pub fn app_exit(&self) -> Result<Value, String> {
        self.request("POST", "/api/app/exit", Some(&json!({})))
    }

    pub fn signin_email(&self, email: &str, password: &str) -> Result<Value, String> {
        self.request(
            "POST",
            "/api/signin",
            Some(&json!({ "email": email, "password": password })),
        )
    }

    pub fn signin_step(&self, id: &str, value: &str) -> Result<Value, String> {
        let ep = format!("/api/signin/{id}");
        self.request("POST", &ep, Some(&json!({ "value": value })))
    }

    pub fn get_signin_status(&self, id: &str) -> Result<Value, String> {
        let ep = format!("/api/signin/{id}");
        self.request("GET", &ep, None)
    }

    pub fn cancel_signin(&self, id: &str) -> Result<Value, String> {
        let ep = format!("/api/signin/{id}");
        self.request("DELETE", &ep, None)
    }

    pub fn signin_browser(&self, email: &str, session_token: &str) -> Result<Value, String> {
        self.request(
            "POST",
            "/api/signin/browser",
            Some(&json!({ "email": email, "session_token": session_token })),
        )
    }

    pub fn start_browser_proxy(&self) -> Result<String, String> {
        let v = self.request("POST", "/api/signin/browser/proxy", Some(&json!({})))?;
        v.get("address")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Browser proxy did not return an address".to_string())
    }

    pub fn stop_browser_proxy(&self) -> Result<Value, String> {
        self.request("DELETE", "/api/signin/browser/proxy", None)
    }

    pub fn activate_account(&self, id: &str) -> Result<Value, String> {
        let ep = format!("/api/accounts/{id}/activate");
        self.request("POST", &ep, Some(&json!({})))
    }

    pub fn set_account_enabled(&self, id: &str, enabled: bool) -> Result<Value, String> {
        let ep = format!("/api/accounts/{id}/enabled");
        self.request("POST", &ep, Some(&json!({ "enabled": enabled })))
    }

    pub fn refresh_account(&self, id: &str) -> Result<Value, String> {
        let ep = format!("/api/accounts/{id}/refresh");
        self.request("POST", &ep, Some(&json!({})))
    }

    pub fn delete_account(&self, id: &str) -> Result<Value, String> {
        let ep = format!("/api/accounts/{id}");
        self.request("DELETE", &ep, None)
    }

    pub fn reorder_accounts(&self, ids: &[String]) -> Result<Value, String> {
        self.request("POST", "/api/accounts/order", Some(&json!({ "ids": ids })))
    }

    pub fn restart_proxy(&self) -> Result<Value, String> {
        self.request("POST", "/api/proxy/restart", Some(&json!({})))
    }

    pub fn test_relay(&self) -> Result<Value, String> {
        self.request("POST", "/api/relay/test", Some(&json!({})))
    }

    pub fn test_upstream_proxy(&self) -> Result<Value, String> {
        self.request("POST", "/api/upstream-proxy/test", Some(&json!({})))
    }

    pub fn test_routing(&self, target: &str) -> Result<Value, String> {
        self.request("POST", "/api/routing/test", Some(&json!({ "target": target })))
    }

    pub fn get_connections(&self) -> Result<Value, String> {
        self.request("GET", "/api/connections", None)
    }

    pub fn export_backup(&self) -> Result<Value, String> {
        self.request("GET", "/api/backup", None)
    }

    pub fn import_backup(&self, data: Value) -> Result<Value, String> {
        self.request("POST", "/api/backup/import", Some(&json!({ "data": data })))
    }
}

fn build_http_request(
    addr: &str,
    method: &str,
    path: &str,
    token: Option<&str>,
    body_bytes: &[u8],
) -> String {
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if let Some(tok) = token {
        req.push_str(&format!(
            "Authorization: Bearer {tok}\r\nX-Local-Token: {tok}\r\n"
        ));
    }
    let is_mutating = !method.eq_ignore_ascii_case("GET") && !method.eq_ignore_ascii_case("HEAD");
    if !body_bytes.is_empty() || is_mutating {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body_bytes.len()
        ));
    }
    req.push_str("\r\n");
    req
}

fn decode_chunked(mut input: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let Some(pos) = input.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_str = std::str::from_utf8(&input[..pos])
            .map_err(|_| "Invalid chunk size".to_string())?
            .split(';')
            .next()
            .unwrap_or("")
            .trim();
        let size = usize::from_str_radix(size_str, 16)
            .map_err(|_| format!("Invalid chunk hex: {size_str}"))?;
        input = &input[pos + 2..];
        if size == 0 {
            break;
        }
        if input.len() < size {
            return Err("Truncated chunk".to_string());
        }
        out.extend_from_slice(&input[..size]);
        input = &input[size..];
        if input.starts_with(b"\r\n") {
            input = &input[2..];
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn live_status_smoke() {
        let dir = crate::vpn_process::resolve_data_dir();
        let client = VpnClient::new(crate::vpn_process::VPN_API_ADDR, dir);
        let res = client.get_status();
        println!("LIVE get_status = {res:#?}");
        assert!(res.is_ok(), "get_status failed: {res:?}");
    }

    #[test]
    fn parses_status_and_locations() {
        let raw = r#"{
            "state": {"phase": "running", "message": "Proxy running", "since": "2026-12-19T16:38:53+03:30"},
            "proxy": {"listen": "127.0.0.1:10808", "country_code": "AU", "country_name": "Australia", "city_name": "Australia", "transport": "h2"},
            "selection": "AU",
            "selection_name": "Australia",
            "active_account": {"email": "test@example.com", "active": true},
            "exit": {"ipv4": "45.58.241.31", "country_code": "AU", "country_name": "Australia", "city": "Sydney", "network": "Mozilla Firefox VPN"},
            "warp": {"available": true, "on": true, "ways": ["sni"], "sni_names": ["openai.com"]},
            "system_proxy": "set",
            "system_proxy_supported": true,
            "tun": {"state": "off", "installed": true, "programs_supported": true},
            "tun_supported": true,
            "traffic": {"up": 100, "down": 200}
        }"#;
        let st: VpnStatus = serde_json::from_str(raw).unwrap();
        assert!(st.is_running());
        assert_eq!(st.proxy_addr(), "127.0.0.1:10808");
        assert_eq!(st.system_proxy, "set");
        assert_eq!(st.exit.as_ref().unwrap().city, "Sydney");
    }

    #[test]
    fn decodes_chunked_body() {
        let raw = b"5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        assert_eq!(decode_chunked(raw).unwrap(), b"hello world");
    }

    #[test]
    fn mutating_requests_always_include_json_content_type() {
        let del = build_http_request("127.0.0.1:10821", "DELETE", "/api/accounts/abc", Some("t"), b"");
        assert!(del.contains("Content-Type: application/json\r\n"));
        assert!(del.contains("Content-Length: 0\r\n"));

        let get = build_http_request("127.0.0.1:10821", "GET", "/api/accounts", Some("t"), b"");
        assert!(!get.contains("Content-Type: application/json"));
    }
}
