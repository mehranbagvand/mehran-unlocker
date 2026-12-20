use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::vpn_client::VpnClient;

const BROWSER_CANDIDATES: &[&str] = &[
    "google-chrome",
    "chromium",
    "chromium-browser",
    "brave-browser",
    "microsoft-edge",
];

const FXA_EXTRACT_JS: &str = r#"(() => {
  const scanStorage = (store) => {
    try {
      for (let i = 0; i < store.length; i++) {
        const k = store.key(i);
        const v = store.getItem(k);
        if (!v) continue;
        if (k === '__fxa_storage.accounts') {
          const obj = JSON.parse(v);
          for (const uid of Object.keys(obj)) {
            const acc = obj[uid];
            if (acc && acc.email && acc.sessionToken && /^[0-9a-fA-F]{64}$/.test(acc.sessionToken)) {
              return JSON.stringify({ email: acc.email, session_token: acc.sessionToken });
            }
          }
        }
        if (v.includes('sessionToken') && v.includes('email')) {
          const mTok = v.match(/"sessionToken"\s*:\s*"([0-9a-fA-F]{64})"/);
          const mEm = v.match(/"email"\s*:\s*"([^"]+)"/);
          if (mTok && mEm) {
            return JSON.stringify({ email: mEm[1], session_token: mTok[1] });
          }
        }
      }
    } catch (e) {}
    return "";
  };
  return scanStorage(localStorage) || scanStorage(sessionStorage) || "";
})()"#;

struct TempBrowserGuard {
    child: Option<Child>,
    user_data_dir: PathBuf,
    client: VpnClient,
}

impl Drop for TempBrowserGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&self.user_data_dir);
        let _ = self.client.stop_browser_proxy();
    }
}

/// Runs ArmanVPN-style browser sign-in:
/// 1. Starts `/api/signin/browser/proxy`
/// 2. Launches a Chromium-based browser routed through that proxy with CDP enabled
/// 3. Polls `localStorage` on `accounts.firefox.com` for `email` + 64-hex `sessionToken`
/// 4. Submits `{ email, session_token }` to `POST /api/signin/browser`
pub fn run_browser_signin(client: &VpnClient) -> Result<Value, String> {
    let browser_bin = find_chromium_browser().ok_or_else(|| {
        "No Chromium-based browser found (google-chrome / chromium / brave / edge).".to_string()
    })?;

    let proxy_addr = client.start_browser_proxy()?;
    let cdp_port = pick_free_port()?;
    let user_data_dir = std::env::temp_dir().join(format!(
        "mehran-unlocker-fxa-{}-{}",
        std::process::id(),
        cdp_port
    ));
    let _ = fs::create_dir_all(&user_data_dir);

    let child = Command::new(&browser_bin)
        .arg(format!("--proxy-server=http://{proxy_addr}"))
        .arg(format!("--remote-debugging-port={cdp_port}"))
        .arg("--remote-allow-origins=*")
        .arg(format!("--user-data-dir={}", user_data_dir.display()))
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--app=https://accounts.firefox.com/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| {
            let _ = fs::remove_dir_all(&user_data_dir);
            let _ = client.stop_browser_proxy();
            format!("Failed to launch {browser_bin}: {e}")
        })?;

    let mut guard = TempBrowserGuard {
        child: Some(child),
        user_data_dir,
        client: client.clone(),
    };

    let deadline = Instant::now() + Duration::from_secs(300);
    while Instant::now() < deadline {
        if let Some(child) = &mut guard.child {
            if let Ok(Some(_)) = child.try_wait() {
                return Err("Browser closed before sign-in completed.".to_string());
            }
        }
        if let Ok(Some((email, token))) = poll_cdp_for_fxa_credentials(cdp_port) {
            return client.signin_browser(&email, &token);
        }
        std::thread::sleep(Duration::from_millis(1000));
    }

    Err("Browser sign-in timed out.".to_string())
}

fn find_chromium_browser() -> Option<String> {
    #[cfg(windows)]
    {
        let mut paths = Vec::new();
        for env_key in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
            if let Ok(base) = std::env::var(env_key) {
                let p = PathBuf::from(&base);
                paths.push(p.join("Google/Chrome/Application/chrome.exe"));
                paths.push(p.join("Microsoft/Edge/Application/msedge.exe"));
                paths.push(p.join("BraveSoftware/Brave-Browser/Application/brave.exe"));
            }
        }
        for p in paths {
            if p.is_file() {
                return Some(p.to_string_lossy().to_string());
            }
        }
        for bin in ["chrome.exe", "msedge.exe", "brave.exe"] {
            if let Ok(out) = Command::new("where").arg(bin).output() {
                if out.status.success() {
                    if let Some(first) = String::from_utf8_lossy(&out.stdout).lines().next() {
                        let trimmed = first.trim();
                        if !trimmed.is_empty() {
                            return Some(trimmed.to_string());
                        }
                    }
                }
            }
        }
        return None;
    }

    #[cfg(not(windows))]
    {
        for bin in BROWSER_CANDIDATES {
            if let Ok(out) = Command::new("which").arg(bin).output() {
                if out.status.success() {
                    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !p.is_empty() {
                        return Some(p);
                    }
                }
            }
        }
        None
    }
}

fn pick_free_port() -> Result<u16, String> {
    let listener =
        TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Failed to allocate port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read port: {e}"))?
        .port();
    Ok(port)
}

fn poll_cdp_for_fxa_credentials(port: u16) -> Result<Option<(String, String)>, String> {
    let body = http_get_local(port, "/json")?;
    let targets: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let Some(arr) = targets.as_array() else {
        return Ok(None);
    };
    for t in arr {
        if t.get("type").and_then(|v| v.as_str()) != Some("page") {
            continue;
        }
        let url = t.get("url").and_then(|v| v.as_str()).unwrap_or("");
        if !url.contains("accounts.firefox.com") {
            continue;
        }
        let Some(ws_url) = t.get("webSocketDebuggerUrl").and_then(|v| v.as_str()) else {
            continue;
        };
        if let Ok(Some(creds)) = eval_fxa_via_cdp_ws(port, ws_url) {
            return Ok(Some(creds));
        }
    }
    Ok(None)
}

fn http_get_local(port: u16, path: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().unwrap(),
        Duration::from_millis(800),
    )
    .map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
    let req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).map_err(|e| e.to_string())?;

    let mut raw = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_len = None;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                        let end = pos + 4;
                        header_end = Some(end);
                        let hdrs = String::from_utf8_lossy(&raw[..pos]);
                        for line in hdrs.lines() {
                            if let Some((k, v)) = line.split_once(':') {
                                if k.trim().eq_ignore_ascii_case("content-length") {
                                    content_len = v.trim().parse::<usize>().ok();
                                }
                            }
                        }
                    }
                }
                if let (Some(end), Some(cl)) = (header_end, content_len) {
                    if raw.len() >= end + cl {
                        return Ok(String::from_utf8_lossy(&raw[end..end + cl]).to_string());
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock
                || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                break;
            }
            Err(e) => return Err(e.to_string()),
        }
    }

    let split = header_end.ok_or_else(|| "Bad HTTP response".to_string())?;
    Ok(String::from_utf8_lossy(&raw[split..]).to_string())
}

fn eval_fxa_via_cdp_ws(port: u16, ws_url: &str) -> Result<Option<(String, String)>, String> {
    let path = ws_url
        .split_once(&format!("127.0.0.1:{port}"))
        .map(|(_, p)| p)
        .unwrap_or("/");
    let mut stream = TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().unwrap(),
        Duration::from_millis(800),
    )
    .map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));

    let handshake = format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream
        .write_all(handshake.as_bytes())
        .map_err(|e| e.to_string())?;

    // Read HTTP 101 headers
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while buf.len() < 4096 {
        stream.read_exact(&mut byte).map_err(|e| e.to_string())?;
        buf.push(byte[0]);
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    if !String::from_utf8_lossy(&buf).contains("101") {
        return Err("WebSocket upgrade failed".to_string());
    }

    let cmd = json!({
        "id": 1,
        "method": "Runtime.evaluate",
        "params": {
            "expression": FXA_EXTRACT_JS,
            "returnByValue": true
        }
    })
    .to_string();
    send_ws_text_frame(&mut stream, cmd.as_bytes())?;

    let resp_text = read_ws_text_frame(&mut stream)?;
    let v: Value = serde_json::from_str(&resp_text).map_err(|e| e.to_string())?;
    let raw_val = v
        .pointer("/result/result/value")
        .and_then(|x| x.as_str())
        .unwrap_or("");
    if raw_val.is_empty() {
        return Ok(None);
    }
    let parsed: Value = serde_json::from_str(raw_val).map_err(|e| e.to_string())?;
    let email = parsed
        .get("email")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let token = parsed
        .get("session_token")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if !email.is_empty() && token.len() == 64 {
        Ok(Some((email, token)))
    } else {
        Ok(None)
    }
}

fn send_ws_text_frame(stream: &mut TcpStream, payload: &[u8]) -> Result<(), String> {
    let mut frame = Vec::with_capacity(payload.len() + 14);
    frame.push(0x81); // FIN + text
    let mask = [0x12u8, 0x34, 0x56, 0x78];
    let len = payload.len();
    if len < 126 {
        frame.push(0x80 | (len as u8));
    } else if len <= 65535 {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        frame.push(0x80 | 127);
        frame.extend_from_slice(&(len as u64).to_be_bytes());
    }
    frame.extend_from_slice(&mask);
    for (i, b) in payload.iter().enumerate() {
        frame.push(b ^ mask[i % 4]);
    }
    stream.write_all(&frame).map_err(|e| e.to_string())
}

fn read_ws_text_frame(stream: &mut TcpStream) -> Result<String, String> {
    let mut hdr = [0u8; 2];
    stream.read_exact(&mut hdr).map_err(|e| e.to_string())?;
    let masked = (hdr[1] & 0x80) != 0;
    let mut len = (hdr[1] & 0x7f) as u64;
    if len == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext).map_err(|e| e.to_string())?;
        len = u16::from_be_bytes(ext) as u64;
    } else if len == 127 {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext).map_err(|e| e.to_string())?;
        len = u64::from_be_bytes(ext);
    }
    if len > 1_048_576 {
        return Err("CDP frame too large".to_string());
    }
    let mut mask = [0u8; 4];
    if masked {
        stream.read_exact(&mut mask).map_err(|e| e.to_string())?;
    }
    let mut data = vec![0u8; len as usize];
    stream.read_exact(&mut data).map_err(|e| e.to_string())?;
    if masked {
        for (i, b) in data.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
    }
    Ok(String::from_utf8_lossy(&data).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cdp_extracts_fxa_from_local_storage() {
        let Some(browser) = find_chromium_browser() else {
            return;
        };
        let port = pick_free_port().unwrap();
        let dir = std::env::temp_dir().join(format!("mehran-cdp-test-{}", port));
        let _ = fs::create_dir_all(&dir);
        let tok = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let srv = TcpListener::bind("127.0.0.1:0").unwrap();
        let srv_port = srv.local_addr().unwrap().port();
        let html_body = format!(
            "<!doctype html><script>localStorage.setItem('__fxa_storage.accounts', JSON.stringify({{u1:{{email:'u@example.com',sessionToken:'{tok}'}}}}));</script>"
        );
        std::thread::spawn(move || {
            for stream in srv.incoming().flatten().take(3) {
                let mut s = stream;
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    html_body.len(),
                    html_body
                );
                let _ = s.write_all(resp.as_bytes());
            }
        });
        let page_url = format!("http://127.0.0.1:{srv_port}/");
        let mut child = Command::new(&browser)
            .arg("--headless=new")
            .arg(format!("--remote-debugging-port={port}"))
            .arg("--remote-allow-origins=*")
            .arg(format!("--user-data-dir={}", dir.display()))
            .arg(&page_url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();

        let mut found = None;
        for _ in 0..25 {
            if let Ok(body) = http_get_local(port, "/json") {
                if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&body) {
                    for t in arr {
                        if t.get("type").and_then(|v| v.as_str()) == Some("page") {
                            if let Some(ws) = t.get("webSocketDebuggerUrl").and_then(|v| v.as_str()) {
                                match eval_fxa_via_cdp_ws(port, ws) {
                                    Ok(Some(creds)) => {
                                        found = Some(creds);
                                        break;
                                    }
                                    Ok(None) => {}
                                    Err(e) => eprintln!("CDP ERR: {e}"),
                                }
                            }
                        }
                    }
                }
            }
            if found.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }

        let _ = child.kill();
        let _ = child.wait();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(found, Some(("u@example.com".to_string(), tok.to_string())));
    }
}
