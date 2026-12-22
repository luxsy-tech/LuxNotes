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

/// Chooses the asset the self-updater should swap in.
///
/// A release carries both `LuxNotes-Setup-*.exe` (the installer, for new
/// installs) and `luxnotes.exe` (the application, for in-app updates). The
/// updater must pick the application: replacing the installed executable with
/// the installer would break it. Names containing "setup" are never binaries
/// as far as the updater is concerned.
fn select_binary_asset<'a>(assets: &'a [(String, String)]) -> Option<(&'a str, &'a str)> {
    const NOT_A_BINARY: u8 = u8::MAX;
    let mut best: Option<(u8, usize)> = None;
    for (i, (name, url)) in assets.iter().enumerate() {
        if url.is_empty() {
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
        if best.map_or(true, |(r, _)| rank < r) {
            best = Some((rank, i));
        }
    }
    best.map(|(_, i)| (assets[i].0.as_str(), assets[i].1.as_str()))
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
        let candidates: Vec<(String, String)> = assets
            .iter()
            .map(|a| {
                (
                    a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    a.get("browser_download_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                )
            })
            .collect();
        if let Some((name, url)) = select_binary_asset(&candidates) {
            asset_name = name.to_string();
            asset_url = Some(url.to_string());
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
/// The swap has to overwrite the running executable, which needs write access
/// to its own directory. An installation under `Program Files` does not have
/// that without administrator rights, so in that case the files are staged in
/// the user's temp folder and the swap script is started elevated — Windows
/// then shows the UAC consent prompt. Portable installs (a folder the user
/// owns) keep the old, silent path.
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

    // Decide where to stage: next to the executable when that directory
    // accepts a write, otherwise the user's temp folder with an elevated
    // swap. The probe is only the first opinion — if the real write still
    // fails (a locked or read-only leftover from an earlier attempt, an
    // ACL the probe did not trip over), fall back to the elevated path
    // instead of reporting "access denied" for the whole update.
    let mut needs_elevation = !dir_is_writable(&dir);
    let mut stage = if needs_elevation {
        std::env::temp_dir()
    } else {
        dir.clone()
    };
    let mut tmp = stage.join("luxnotes.update.exe");
    let bytes = get_bytes(asset_url)?;
    if let Err(first) = std::fs::write(&tmp, &bytes) {
        let _ = std::fs::remove_file(&tmp);
        needs_elevation = true;
        stage = std::env::temp_dir();
        tmp = stage.join("luxnotes.update.exe");
        if let Err(second) = std::fs::write(&tmp, &bytes) {
            return Err(format!(
                "cannot write the update next to the program ({first}) \
                 nor to the temp folder ({second})"
            ));
        }
    }

    // Replace the running executable by parking the new one and letting a
    // detached script do the swap once we have exited.
    let script = stage.join("luxnotes-update.cmd");
    let target_str = current.display().to_string();
    let tmp_str = tmp.display().to_string();
    // The elevated script must not hand the app back with `start`: child
    // processes inherit the admin token and the app would then run elevated
    // forever. `explorer.exe` launches it through the logged-on user's
    // session instead, so it comes back without administrator rights.
    let restart = if needs_elevation {
        format!("explorer.exe \"{target_str}\"")
    } else {
        format!("start \"\" \"{target_str}\"")
    };
    // The script waits for the running program to exit before it can move the
    // new executable into place.
    //
    // Two things matter for the shape of this file:
    //
    // * No `goto` out of a parenthesised block. cmd re-reads the batch file
    //   whenever it jumps, and a jump that confuses the parser leaves an
    //   interactive prompt behind instead of ending.
    // * `del "%~f0"` is the very last line, on both paths. Anything after it
    //   would have to be read from a file that no longer exists, which is
    //   exactly "the batch file cannot be found".
    //
    // `ping` rather than `timeout`: timeout needs an interactive console and
    // fails in a detached window, spinning the loop at full speed.
    let body = format!(
        "@echo off\r\n\
         setlocal\r\n\
         set /a n=0\r\n\
         :retry\r\n\
         move /y \"{tmp_str}\" \"{target_str}\" >nul 2>nul\r\n\
         if not exist \"{tmp_str}\" goto done\r\n\
         set /a n+=1\r\n\
         if %n% geq 120 goto failed\r\n\
         ping -n 2 127.0.0.1 >nul\r\n\
         goto retry\r\n\
         :done\r\n\
         {restart}\r\n\
         goto cleanup\r\n\
         :failed\r\n\
         goto cleanup\r\n\
         :cleanup\r\n\
         del \"%~f0\"\r\n"
    );
    std::fs::write(&script, body).map_err(|e| format!("cannot write updater: {e}"))?;

    if needs_elevation {
        spawn_elevated(&script)
    } else {
        spawn_detached(&script)
    }
}

/// `true` when a file can be created in `dir`.
///
/// Probing is more reliable than inspecting the path: it also covers installs
/// into directories that are writable for other reasons, and it fails for
/// exactly the case that matters — `Program Files` without admin rights.
fn dir_is_writable(dir: &std::path::Path) -> bool {
    let probe = dir.join(".luxnotes-write-probe");
    if std::fs::write(&probe, b"").is_err() {
        return false;
    }
    let _ = std::fs::remove_file(&probe);
    true
}

/// Starts the swap script detached, without a visible window in the
/// foreground.
///
/// Detaching completely matters: otherwise the updater script (and the
/// restarted app) inherit our handles and a caller that redirects stdout,
/// e.g. `luxnotes update --install > log.txt`, would block until they exit.
fn spawn_detached(script: &std::path::Path) -> Result<(), String> {
    // Run the script directly instead of going through `start`. `start` opens
    // its own console, and when it cannot resolve what it was handed it drops
    // to an interactive prompt — "the batch file cannot be found" followed by
    // a blinking cursor in Program Files. `cmd /C call …` always returns, and
    // CREATE_NO_WINDOW keeps the update from flashing a console at all.
    let mut cmd = std::process::Command::new("cmd");
    cmd.args(["/C", "call", script.to_string_lossy().as_ref()])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("cannot start the updater: {e}"))
}

/// Starts the swap script with administrator rights.
///
/// `ShellExecuteW` with the `runas` verb is the only way to trigger the UAC
/// consent prompt; a plain `Command::spawn` cannot elevate. The return value
/// of `ShellExecuteW` is the error code when it is 32 or less — 1223 means
/// the user declined the prompt, which is reported as such instead of as a
/// generic failure.
#[cfg(windows)]
fn spawn_elevated(script: &std::path::Path) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    // `cmd /C call "<script>"` — no `start`, so there is no second console
    // that could end up sitting at an interactive prompt. Minimized: the
    // elevated swap should be out of the way, and it closes itself as soon
    // as cmd returns.
    let params = format!("/C call \"{}\"", script.display());
    let operation = wide(OsStr::new("runas"));
    let program = wide(OsStr::new("cmd.exe"));
    let parameters = wide(OsStr::new(&params));

    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            program.as_ptr(),
            parameters.as_ptr(),
            std::ptr::null(),
            6, // SW_MINIMIZE
        )
    };
    if rc <= 32 {
        return Err(match rc as i32 {
            1223 => "the update needs administrator rights and the request was declined"
                .to_string(),
            2 | 3 => "cannot find cmd.exe to run the elevated updater".to_string(),
            code => format!("cannot start the elevated updater (Windows error {code})"),
        });
    }
    Ok(())
}

#[cfg(not(windows))]
fn spawn_elevated(_script: &std::path::Path) -> Result<(), String> {
    Err("installing into a protected directory needs administrator rights, \
         which this platform cannot request"
        .to_string())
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

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> (String, String) {
        (name.to_string(), format!("https://example.invalid/{name}"))
    }

    /// A release ships the installer *and* the application. The updater has to
    /// take the application: swapping in the installer would replace the
    /// executable with a setup program.
    #[test]
    fn updater_picks_the_application_not_the_installer() {
        for names in [
            vec!["LuxNotes-Setup-1.3.0.exe", "luxnotes.exe"],
            vec!["luxnotes.exe", "LuxNotes-Setup-1.3.0.exe"],
            vec!["LuxNotes-Setup-1.3.0.exe", "LUXNOTES.EXE", "README.md"],
        ] {
            let assets: Vec<(String, String)> = names.iter().map(|n| asset(n)).collect();
            let picked = select_binary_asset(&assets)
                .unwrap_or_else(|| panic!("no asset picked from {names:?}"));
            assert_eq!(
                picked.0.to_ascii_lowercase(),
                "luxnotes.exe",
                "wrong asset picked from {names:?}"
            );
        }
    }

    #[test]
    fn updater_ignores_installers_and_non_binaries() {
        let assets: Vec<(String, String)> =
            ["LuxNotes-Setup-1.3.0.exe", "README.md", "icon.svg"]
                .iter()
                .map(|n| asset(n))
                .collect();
        assert!(
            select_binary_asset(&assets).is_none(),
            "an installer must never be selected as the update payload"
        );
    }

    #[test]
    fn updater_falls_back_to_an_unnamed_executable() {
        let assets: Vec<(String, String)> =
            ["luxnotes-win-x64.exe", "LuxNotes-Setup-1.3.0.exe"]
                .iter()
                .map(|n| asset(n))
                .collect();
        assert_eq!(
            select_binary_asset(&assets).unwrap().0,
            "luxnotes-win-x64.exe"
        );
    }

    #[test]
    fn updater_skips_assets_without_a_download_url() {
        let mut assets = vec![asset("luxnotes.exe")];
        assets[0].1 = String::new();
        assets.push(asset("other.exe"));
        assert_eq!(select_binary_asset(&assets).unwrap().0, "other.exe");
    }

    #[test]
    fn version_comparison() {
        assert!(is_newer("1.1.0", "1.0.0"));
        assert!(is_newer("v2.0.0", "1.9.9"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.0", "1.0.0"));
        assert!(is_newer("1.0.1", "1.0.0"));
        assert!(!is_newer("1.0", "1.0.1"));
    }

    /// The probe has to say yes for a directory the user owns — that is what
    /// keeps portable installs silent instead of popping a UAC prompt.
    #[test]
    fn writability_probe_accepts_a_user_directory() {
        let own = std::env::temp_dir().join("luxnotes-write-probe-test");
        std::fs::create_dir_all(&own).expect("temp dir");
        assert!(
            dir_is_writable(&own),
            "a directory the user owns must probe as writable"
        );
        let _ = std::fs::remove_dir_all(&own);
    }

    /// And it has to say no for one that refuses writes. An explicit deny
    /// ACE applies even to an elevated token, so this reproduces what
    /// `Program Files` looks like to a process without administrator rights
    /// no matter how the test runner was started — that difference is what
    /// switches the updater over to the UAC path.
    #[cfg(windows)]
    #[test]
    fn writability_probe_detects_a_protected_directory() {
        let dir = std::env::temp_dir().join("luxnotes-protected-probe");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create test dir");
        let dir_s = dir.to_string_lossy().to_string();

        let deny = std::process::Command::new("icacls")
            .args([&dir_s, "/deny", "*S-1-1-0:(OI)(CI)W"])
            .output()
            .expect("run icacls");
        assert!(
            deny.status.success(),
            "icacls failed: {}",
            String::from_utf8_lossy(&deny.stderr)
        );

        // Result first, cleanup second: a failing assertion must not leave a
        // deny ACE behind in the temp directory.
        let writable = dir_is_writable(&dir);

        let _ = std::process::Command::new("icacls")
            .args([&dir_s, "/remove:d", "*S-1-1-0"])
            .output();
        let _ = std::fs::remove_dir_all(&dir);

        assert!(
            !writable,
            "a directory that denies writes must probe as not writable"
        );
    }
}
