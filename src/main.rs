#![cfg_attr(windows, windows_subsystem = "windows")]
//! LuxNotes — Markdown reader and exporter.
//!
//! Usage:
//!   luxnotes                       launch the GUI
//!   luxnotes <file.md>             open a file in the GUI
//!   luxnotes render <file.md>      print the plain-text rendering to stdout
//!   luxnotes export <file.md> ...  convert to PDF / HTML / plain text

mod app;
mod export;
mod fonts;
mod i18n;
mod markdown;
mod render;
mod settings;
mod update;

use eframe::egui;
use std::path::{Path, PathBuf};

/// A binary built with `windows_subsystem = "windows"` gets no console of its
/// own — which is what we want for a GUI app, but it would also swallow the
/// output of the CLI subcommands. Attach to the console of the process that
/// started us so `luxnotes export …` still prints to the terminal. This never
/// allocates a new console window, so starting the GUI stays silent.
#[cfg(windows)]
fn attach_parent_console() {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
        fn GetStdHandle(n_std_handle: i32) -> *mut c_void;
        fn SetStdHandle(n_std_handle: i32, h: *mut c_void) -> i32;
        fn CreateFileW(
            file_name: *const u16,
            desired_access: u32,
            share_mode: u32,
            security_attributes: *mut c_void,
            creation_disposition: u32,
            flags_and_attributes: u32,
            template_file: *mut c_void,
        ) -> *mut c_void;
    }

    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    const STD_OUTPUT_HANDLE: i32 = -11;
    const STD_ERROR_HANDLE: i32 = -12;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const OPEN_EXISTING: u32 = 3;
    const INVALID_HANDLE_VALUE: isize = -1;

    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);

        // `AttachConsole` alone is not always enough: when the process was
        // started without inherited handles, rebind stdout/stderr to CONOUT$.
        let conout: Vec<u16> = "CONOUT$\0".encode_utf16().collect();
        for handle in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            let current = GetStdHandle(handle);
            if current.is_null() || current as isize == INVALID_HANDLE_VALUE {
                let file = CreateFileW(
                    conout.as_ptr(),
                    GENERIC_WRITE,
                    FILE_SHARE_WRITE,
                    std::ptr::null_mut(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                );
                if !file.is_null() && file as isize != INVALID_HANDLE_VALUE {
                    SetStdHandle(handle, file);
                }
            }
        }
    }
}

#[cfg(not(windows))]
fn attach_parent_console() {}

/// Window and taskbar icon, rasterised from `assets/icon.svg` and regenerated
/// by `cargo run --example make_icon`.
fn window_icon() -> egui::IconData {
    let loaded = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .ok()
        .map(|img| img.to_rgba8())
        .map(|img| image::imageops::resize(&img, 256, 256, image::imageops::FilterType::Lanczos3));

    match loaded {
        Some(img) => {
            let (width, height) = (img.width(), img.height());
            egui::IconData {
                rgba: img.into_raw(),
                width,
                height,
            }
        }
        None => egui::IconData {
            rgba: vec![0, 0, 0, 0],
            width: 1,
            height: 1,
        },
    }
}

fn main() {
    attach_parent_console();

    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(|s| s.as_str()) {
        Some("export") => {
            if let Err(e) = cli_export(&args[1..]) {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        Some("render") => {
            if let Err(e) = cli_render(&args[1..]) {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        Some("update") => {
            if let Err(e) = cli_update(&args[1..]) {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        Some("--help") | Some("-h") | Some("help") => print_help(),
        Some(file) if !file.starts_with('-') => {
            log_launch(&args);
            run_gui(Some(PathBuf::from(file)));
        }
        _ => run_gui(None),
    }
}

/// Appends one line to `%LOCALAPPDATA%\LuxNotes\launch.log`.
///
/// Only records anything when a file was passed on the command line. It is
/// what tells "the shell never started the program" apart from "it started
/// but showed nothing" — the two look identical from the outside, and that
/// difference is exactly what decides whether a failed open is a registry
/// problem or a startup problem.
pub(crate) fn log_event(msg: &str) {
    if !TRACE.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let Some(base) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let dir = PathBuf::from(base).join("LuxNotes");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("launch.log");
    // Start over rather than grow without bound.
    if std::fs::metadata(&path).map(|m| m.len() > 64 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format!("t={stamp} {msg}\n");
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = f.write_all(line.as_bytes());
    }
}

/// Set when the process was started with a file, so the trace only exists
/// for the launches we actually need to explain.
static TRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn log_launch(args: &[String]) {
    TRACE.store(true, std::sync::atomic::Ordering::Relaxed);
    let cwd = std::env::current_dir().ok();
    log_event(&format!(
        "start pid={} argv={args:?} cwd={cwd:?}",
        std::process::id()
    ));
}

/// Shows a modal error box.
///
/// The GUI runs with `windows_subsystem = "windows"`, so `eprintln!` goes to a
/// console that does not exist — a failed start used to be completely silent,
/// which looks exactly like "clicking does nothing".
#[cfg(windows)]
fn show_fatal(title: &str, text: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    let body = wide(OsStr::new(text));
    let caption = wide(OsStr::new(title));
    const MB_ICONERROR: u32 = 0x10;
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            caption.as_ptr(),
            MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_fatal(_title: &str, text: &str) {
    eprintln!("{text}");
}

/// Removes a leftover swap script from an earlier update.
///
/// The script deletes itself as its very last line, but that can fail — the
/// file may still be locked by the console that ran it, or the machine may
/// have been switched off in between. A stale one is harmless, but cleaning
/// it here keeps the program directory tidy and stops a later run from
/// picking up an outdated script.
fn cleanup_updater_leftovers() {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.to_path_buf());
        }
    }
    // The elevated path stages the script in the user's temp folder.
    dirs.push(std::env::temp_dir());
    for dir in dirs {
        let _ = std::fs::remove_file(dir.join("luxnotes-update.cmd"));
    }
}

fn run_gui(open: Option<PathBuf>) {
    cleanup_updater_leftovers();
    let make_options = |renderer: eframe::Renderer| eframe::NativeOptions {
        renderer,
        viewport: egui::ViewportBuilder::default()
            .with_title("LuxNotes")
            .with_inner_size([1180.0, 800.0])
            .with_min_inner_size([640.0, 420.0])
            .with_icon(window_icon()),
        wgpu_options: wgpu_config(),
        ..Default::default()
    };

    // `wgpu` works without OpenGL (Direct3D 12 + WARP on Windows, Vulkan on
    // Linux, Metal on macOS), so it is tried first; `glow` is the fallback on
    // machines where OpenGL is available but wgpu is not.
    let mut errors: Vec<String> = Vec::new();
    for renderer in [eframe::Renderer::Wgpu, eframe::Renderer::Glow] {
        log_event(&format!("renderer={renderer:?} starting"));
        let open = open.clone();
        match eframe::run_native(
            "LuxNotes",
            make_options(renderer),
            Box::new(move |cc| Ok(Box::new(app::LuxNotesApp::new(cc, open)))),
        ) {
            Ok(()) => return,
            Err(e) => {
                let msg = format!("Renderer {renderer:?}: {e}");
                eprintln!("{msg}");
                log_event(&format!("renderer={renderer:?} failed: {e}"));
                errors.push(msg);
            }
        }
    }

    let detail = if errors.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", errors.join("\n"))
    };
    let text = format!(
        "LuxNotes could not be started (no wgpu/OpenGL available).{detail}\n\n\
         The export functions still work without the GUI:\n\
         luxnotes export <file.md> --all -o <target>"
    );
    eprintln!("GUI konnte nicht gestartet werden (kein wgpu/OpenGL verfügbar).{detail}");
    show_fatal("LuxNotes", &text);
    std::process::exit(1);
}

/// wgpu adapter selection: prefer a real GPU, but accept a software
/// rasteriser (WARP / llvmpipe) so the reader also runs on VMs and servers
/// that have no graphics driver at all.
fn wgpu_config() -> egui_wgpu::WgpuConfiguration {
    use egui_wgpu::wgpu;

    let mut cfg = egui_wgpu::WgpuConfiguration::default();
    // Without a GPU the swapchain may fall back to an uncapped presentation
    // mode and render far more frames than the screen can show. Force vsync so
    // we never do more work than the display can use.
    cfg.present_mode = egui_wgpu::wgpu::PresentMode::Fifo;
    if let egui_wgpu::WgpuSetup::CreateNew(create) = &mut cfg.wgpu_setup {
        create.instance_descriptor.backends = wgpu::Backends::all();
        create.native_adapter_selector = Some(std::sync::Arc::new(
            |adapters: &[wgpu::Adapter], _surface: Option<&wgpu::Surface<'_>>| {
                fn rank(a: &wgpu::Adapter) -> u8 {
                    match a.get_info().device_type {
                        wgpu::DeviceType::DiscreteGpu => 0,
                        wgpu::DeviceType::IntegratedGpu => 1,
                        wgpu::DeviceType::VirtualGpu => 2,
                        wgpu::DeviceType::Cpu => 4,
                        _ => 3,
                    }
                }

                let mut best: Option<&wgpu::Adapter> = None;
                for a in adapters {
                    let r = rank(a);
                    if best.map_or(true, |b| r < rank(b)) {
                        best = Some(a);
                    }
                }
                best.cloned()
                    .ok_or_else(|| "no wgpu adapter available".to_string())
            },
        ));
    }
    cfg
}

fn print_help() {
    println!(
        "LuxNotes — Markdown reader & exporter

USAGE:
    luxnotes                                  launch the GUI
    luxnotes <file.md>                        open a file in the GUI
    luxnotes render <file.md>                 print plain text to stdout
    luxnotes export <file.md> [OPTIONS]       convert to other formats
    luxnotes update [--install]               check for / install a new version

EXPORT OPTIONS:
    --pdf                 write a PDF
    --html                write a self-contained HTML file
    --txt                 write plain text
    --all                 all of the above (default when no format is given)
    -o, --out <PATH>      output file (single format) or output directory
    --dark                force the dark palette in HTML output
    --light               force the light palette in HTML output
    --no-embed            keep image links in HTML instead of inlining them
"
    );
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

fn cli_render(args: &[String]) -> Result<(), String> {
    let path = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .ok_or_else(|| "usage: luxnotes render <file.md>".to_string())?;
    let src = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let doc = markdown::parse(&src);
    print!("{}", export::to_text(&doc));
    Ok(())
}

/// Checks GitHub releases for a newer version, optionally installing it.
fn cli_update(args: &[String]) -> Result<(), String> {
    let install = args.iter().any(|a| a == "--install");

    println!("LuxNotes {}", env!("CARGO_PKG_VERSION"));
    println!("Looking at https://github.com/{} ...", update::REPO);

    match update::check(env!("CARGO_PKG_VERSION"))? {
        None => {
            println!("You are already on the latest version.");
        }
        Some(release) => {
            println!("New version available: {}", release.version);
            if !release.title.is_empty() {
                println!("  {}", release.title);
            }
            if !release.notes.is_empty() {
                println!("\n{}\n", release.notes);
            }
            println!("Release page: {}", release.url);

            match &release.asset_url {
                None => println!(
                    "This release does not contain an executable, install it manually."
                ),
                Some(url) if install => {
                    println!("Downloading {} ...", release.asset_name);
                    update::install(&release)?;
                    println!("Done. The application restarts and replaces itself now.");
                }
                Some(_) => {
                    println!("Asset: {}", release.asset_name);
                    println!("Run `luxnotes update --install` to install it.");
                }
            }
        }
    }
    Ok(())
}

fn cli_export(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut out: Option<String> = None;
    let mut want_pdf = false;
    let mut want_html = false;
    let mut want_txt = false;
    let mut dark: Option<bool> = None;
    let mut embed = true;

    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--pdf" => want_pdf = true,
            "--html" => want_html = true,
            "--txt" => want_txt = true,
            "--all" => {
                want_pdf = true;
                want_html = true;
                want_txt = true;
            }
            "--dark" => dark = Some(true),
            "--light" => dark = Some(false),
            "--no-embed" => embed = false,
            "-o" | "--out" => {
                i += 1;
                out = args.get(i).cloned();
                if out.is_none() {
                    return Err("--out needs a path".to_string());
                }
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}"));
            }
            other => {
                if input.is_some() {
                    return Err(format!("unexpected argument: {other}"));
                }
                input = Some(other.to_string());
            }
        }
        i += 1;
    }

    let input = input.ok_or_else(|| "usage: luxnotes export <file.md> [options]".to_string())?;
    if !want_pdf && !want_html && !want_txt {
        want_pdf = true;
        want_html = true;
        want_txt = true;
    }

    let src = std::fs::read_to_string(&input).map_err(|e| format!("cannot read {input}: {e}"))?;
    let doc = markdown::parse(&src);
    let base_dir = Path::new(&input)
        .parent()
        .map(|p| p.to_path_buf())
        .filter(|p| !p.as_os_str().is_empty());

    let stem = Path::new(&input)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "document".to_string());

    let out_path = out.map(PathBuf::from);
    let single = [want_pdf, want_html, want_txt].iter().filter(|x| **x).count() == 1;

    // `--out` is a file when exactly one format is requested and the path has a
    // file extension; otherwise it names (or creates) an output directory.
    let out_is_dir = match &out_path {
        Some(p) => p.is_dir() || p.extension().is_none(),
        None => false,
    };

    let target = |ext: &str| -> PathBuf {
        match &out_path {
            Some(p) if single && !out_is_dir => p.clone(),
            Some(p) => {
                let dir = if out_is_dir {
                    p.clone()
                } else {
                    p.parent().map(|d| d.to_path_buf()).unwrap_or_default()
                };
                if !dir.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(&dir);
                }
                dir.join(format!("{stem}.{ext}"))
            }
            None => PathBuf::from(format!("{stem}.{ext}")),
        }
    };

    if want_pdf {
        let path = target("pdf");
        let opts = export::PdfOptions {
            title: doc.title().unwrap_or_else(|| stem.clone()),
            author: String::new(),
            base_dir: base_dir.clone(),
            ..Default::default()
        };
        let bytes = export::to_pdf(&doc, &opts)?;
        std::fs::write(&path, bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }

    if want_html {
        let path = target("html");
        let opts = export::HtmlOptions {
            base_dir: base_dir.clone(),
            force_dark: dark,
            embed_images: embed,
        };
        let html = export::to_html(&doc, &doc.title().unwrap_or_else(|| stem.clone()), &opts);
        std::fs::write(&path, html).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }

    if want_txt {
        let path = target("txt");
        let txt = export::to_text(&doc);
        std::fs::write(&path, txt).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }

    Ok(())
}
