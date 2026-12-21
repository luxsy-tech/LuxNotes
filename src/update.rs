//! Update check against GitHub releases, including self-installation.
//!
//! The checker reads `https://api.github.com/repos/<owner>/<repo>/releases/latest`
//! and compares the tag against the running version. Installing downloads the
//! Windows executable from the release, parks it next to the current one and
//! hands the swap to a tiny batch script, because a running executable cannot
//! replace itself on Windows.

use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

/// GitHub repository the updates come from.
pub const REPO: &str = "luxsy-tech/LuxNotes";

const USER_AGENT: &str = concat!("LuxNotes/", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Debug)]
pub struct Release {
    /// Version without the leading `v`, e.g. `1.1.0`.
    pub version: String,
    /// Release title as shown in the UI.
    pub title: String,
    /// Short description (first lines of the release body).
    pub notes: String,
    /// Release page in the browser.
    pub url: String,
    /// Direct download URL of the Windows executable, when the release has one.
    pub asset_url: Option<String>,
    pub asset_name: String,
}

/// The newest release that is actually newer than `current`.
pub fn check(current: &str) -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let body = get(&url)?;
    let value: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("unexpected response: {e}"))?;

    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let version = tag.trim().trim_start_matches('v').to_string();
    if version.is_empty() {
        return Err("the release has no version tag".to_string());
    }
    if !is_newer(&version, current) {
        return Ok(None);
    }

    let title = value
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(&version)
        .to_string();
    let body = value.get("body").and_then(|v| v.as_str()).unwrap_or("");
    let notes: String = body.lines().take(6).collect::<Vec<_>>().join("\n");

    let url = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(&format!("https://github.com/{REPO}/releases"))
        .to_string();

    // Pick the asset the self-updater can swap in: the application binary.
    // A release also carries the installer (LuxNotes-Setup-x.y.z.exe), which
    // must NOT be downloaded as a replacement for the executable.
    let assets = value.get("assets").and_then(|v| v.as_array());
    let mut asset_url = None;
    let mut asset_name = String::new();
    if let Some(assets) = assets {
        // Lower rank wins.
        const NOT_A_BINARY: u8 = u8::MAX;
        let mut best: Option<(String, String, u8)> = None;
        for a in assets {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let dl = a
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if dl.is_empty() {
                continue;
            }
            let lower = name.to_ascii_lowercase();
            let rank = if lower == "luxnotes.exe" {
                0
            } else if lower.ends_with(".exe") && !lower.contains("setup") {
                1
            } else {
                NOT_A_BINARY
            };
            if rank == NOT_A_BINARY {
                continue;
            }
            let better = match &best {
                None => true,
                Some((_, _, r)) => rank < *r,
            };
            if better {
                best = Some((name.to_string(), dl.to_string(), rank));
            }
        }
        if let Some((name, dl, _)) = best {
            asset_name = name;
            asset_url = Some(dl);
        }
    }

    Ok(Some(Release {
        version,
        title,
        notes,
        url,
        asset_url,
        asset_name,
    }))
}

/// Downloads the release executable and prepares the swap.
///
/// Returns the path of the restart script that has been spawned.
pub fn install(release: &Release) -> Result<(), String> {
    let asset_url = release
        .asset_url
        .as_ref()
        .ok_or_else(|| "this release contains no executable".to_string())?;

    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = current
        .parent()
        .map(PathBuf::from)
        .ok_or_else(|| "cannot determine the executable directory".to_string())?;

    let tmp = dir.join("luxnotes.update.exe");
    let bytes = get_bytes(asset_url)?;
    std::fs::write(&tmp, &bytes).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;

    // Replace the running executable by parking the new one beside it and
    // letting a detached script do the swap once we have exited.
    let script = dir.join("luxnotes-update.cmd");
    let target = current.clone();
    let tmp_str = tmp.display().to_string();
    let target_str = target.display().to_string();
    let body = format!(
        "@echo off\r\n\
         setlocal\r\n\
         :retry\r\n\
         move /y \"{tmp_str}\" \"{target_str}\" >nul 2>nul\r\n\
         if exist \"{tmp_str}\" (\r\n\
           timeout /t 1 /nobreak >nul\r\n\
           goto retry\r\n\
         )\r\n\
         start \"\" \"{target_str}\"\r\n\
         del \"%~f0\"\r\n"
    );
    std::fs::write(&script, body).map_err(|e| format!("cannot write updater: {e}"))?;

    std::process::Command::new("cmd")
        .args(["/C", "start", "", "/MIN", script.to_string_lossy().as_ref()])
        // Detach completely: otherwise the updater script (and the restarted
        // app) inherit our handles and a caller that redirects stdout, e.g.
        // `luxnotes update --install > log.txt`, would block until they exit.
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start the updater: {e}"))?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Version comparison
// ---------------------------------------------------------------------------

/// `true` when `remote` describes a newer release than `current`.
pub fn is_newer(remote: &str, current: &str) -> bool {
    let r = parse_version(remote);
    let c = parse_version(current);
    for i in 0..r.len().max(c.len()) {
        let a = r.get(i).copied().unwrap_or(0);
        let b = c.get(i).copied().unwrap_or(0);
        if a != b {
            return a > b;
        }
    }
    false
}

fn parse_version(s: &str) -> Vec<u64> {
    let s = s.trim().trim_start_matches('v');
    let core: String = s
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    core.split('.')
        .filter_map(|p| p.parse::<u64>().ok())
        .collect()
}

// ---------------------------------------------------------------------------
// Networking
// ---------------------------------------------------------------------------

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .build()
}

fn get(url: &str) -> Result<String, String> {
    let resp = agent()
        .get(url)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| network_error(e))?;
    resp.into_string()
        .map_err(|e| format!("cannot read the response: {e}"))
}

fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = agent()
        .get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| network_error(e))?;
    let mut buf = Vec::new();
    resp.into_reader()
        .read_to_end(&mut buf)
        .map_err(|e| format!("download failed: {e}"))?;
    Ok(buf)
}

fn network_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => match code {
            404 => format!(
                "no releases found for {REPO} yet — the first release has to be published first"
            ),
            403 => "GitHub rejected the request (rate limit?) — try again later".to_string(),
            other => format!("GitHub answered with status {other}"),
        },
        other => format!("no connection: {other}"),
    }
}
