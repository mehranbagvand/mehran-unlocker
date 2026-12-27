use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/mehranbagvand/mehran-unlocker/releases/latest";
const LATEST_RELEASE_URL: &str =
    "https://github.com/mehranbagvand/mehran-unlocker/releases/latest";

pub struct UpdateCheck {
    pub summary: String,
    pub release_url: Option<String>,
}

pub fn can_pull_and_rebuild() -> bool {
    !cfg!(windows) && resolve_repo_dir().is_some()
}

pub fn check_release_on_startup() -> Option<UpdateCheck> {
    let chk = check_github_release().ok()?;
    if chk.release_url.is_some() {
        Some(chk)
    } else {
        None
    }
}

pub fn check_update() -> Result<UpdateCheck, String> {
    if let Some(repo) = resolve_repo_dir() {
        run_git_cmd(&repo, &["fetch", "origin", "main"])?;
        let st = run_git_cmd(&repo, &["status", "-sb"])?;
        let log = run_git_cmd(&repo, &["log", "-1", "--oneline", "HEAD..origin/main"])
            .unwrap_or_default();
        if log.trim().is_empty() {
            Ok(UpdateCheck {
                summary: format!("{st}\nUp to date."),
                release_url: None,
            })
        } else {
            Ok(UpdateCheck {
                summary: format!("{st}\nAvailable:\n{log}"),
                release_url: Some(LATEST_RELEASE_URL.to_string()),
            })
        }
    } else {
        check_github_release()
    }
}

pub fn pull_and_rebuild() -> Result<String, String> {
    if cfg!(windows) {
        return Err(format!(
            "In-place git rebuild is only supported on Linux source installs. Please download the latest release from GitHub Releases ({LATEST_RELEASE_URL})."
        ));
    }

    let repo = resolve_repo_dir().ok_or_else(|| {
        format!(
            "This is a prebuilt installation (no .git repository found). Please download the latest release from GitHub Releases ({LATEST_RELEASE_URL})."
        )
    })?;

    let out = run_git_cmd(&repo, &["pull", "--ff-only", "origin", "main"])?;
    let build = Command::new("bash")
        .args(["-c", "cargo build --release && bash linux/install.sh"])
        .current_dir(&repo)
        .output()
        .map_err(|e| format!("Rebuild failed: {e}"))?;

    if build.status.success() {
        Ok(format!(
            "{out}\nRebuild & install completed. Restart app to use new version."
        ))
    } else {
        Err(String::from_utf8_lossy(&build.stderr).to_string())
    }
}

fn resolve_repo_dir() -> Option<PathBuf> {
    if let Ok(cwd) = env::current_dir() {
        if cwd.join(".git").exists() {
            return Some(cwd);
        }
    }
    let home = env::var("HOME").unwrap_or_default();
    if !home.is_empty() {
        let candidate = PathBuf::from(&home).join("Downloads/mehran-unlocker");
        if candidate.join(".git").exists() {
            return Some(candidate);
        }
    }
    None
}

fn run_git_cmd(repo: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(repo);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let output = cmd.output().map_err(|e| format!("Failed to run git: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

fn check_github_release() -> Result<UpdateCheck, String> {
    let body = fetch_latest_release_json()?;
    let json: serde_json::Value = serde_json::from_str(&body)
        .map_err(|e| format!("Failed to parse GitHub release response: {e}"))?;

    let tag_name = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            if let Some(msg) = json.get("message").and_then(|v| v.as_str()) {
                format!("GitHub API error: {msg}")
            } else {
                "GitHub release response did not contain tag_name.".to_string()
            }
        })?;

    let html_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(LATEST_RELEASE_URL)
        .to_string();

    let current = env!("CARGO_PKG_VERSION");
    let latest_clean = tag_name.trim_start_matches(['v', 'V']);
    let has_update = match (parse_semver(latest_clean), parse_semver(current)) {
        (Some(latest), Some(cur)) => latest > cur,
        _ => latest_clean != current,
    };

    let summary = if has_update {
        format!(
            "Current version: v{current}\nLatest release: {tag_name}\nA new version is available!"
        )
    } else {
        format!("Current version: v{current}\nLatest release: {tag_name}\nUp to date.")
    };

    Ok(UpdateCheck {
        summary,
        release_url: if has_update { Some(html_url) } else { None },
    })
}

fn fetch_latest_release_json() -> Result<String, String> {
    #[cfg(not(windows))]
    let output = Command::new("curl")
        .args([
            "-sSL",
            "-H",
            "User-Agent: mehran-unlocker",
            LATEST_RELEASE_API,
        ])
        .output()
        .map_err(|e| format!("Failed to run curl: {e}"))?;

    #[cfg(windows)]
    let output = {
        use std::os::windows::process::CommandExt;
        let ps_script = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; (Invoke-WebRequest -UseBasicParsing -Headers @{{'User-Agent'='mehran-unlocker'}} -Uri '{LATEST_RELEASE_API}').Content"
        );
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_script])
            .creation_flags(0x0800_0000)
            .output()
            .map_err(|e| format!("Failed to run powershell: {e}"))?
    };

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(format!(
            "Release check failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let mut parts = s.trim().split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch_raw = parts.next()?.split('-').next()?;
    let patch = patch_raw.parse::<u64>().ok()?;
    Some((major, minor, patch))
}
