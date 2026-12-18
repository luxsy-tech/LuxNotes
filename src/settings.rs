//! User settings, persisted as plain `key=value` lines.
//!
//! The file lives in the usual per-user config location and is also where the
//! chosen language is kept (see [`crate::i18n`]).

use std::path::PathBuf;

use crate::i18n::Lang;

/// Which export the toolbar's primary action triggers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DefaultExport {
    Pdf,
    Html,
    Txt,
    All,
}

impl DefaultExport {
    pub fn code(self) -> &'static str {
        match self {
            DefaultExport::Pdf => "pdf",
            DefaultExport::Html => "html",
            DefaultExport::Txt => "txt",
            DefaultExport::All => "all",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "pdf" => DefaultExport::Pdf,
            "html" => DefaultExport::Html,
            "txt" => DefaultExport::Txt,
            _ => DefaultExport::All,
        }
    }

    /// The format list handed to the export routine.
    pub fn formats(self) -> &'static [&'static str] {
        match self {
            DefaultExport::Pdf => &["pdf"],
            DefaultExport::Html => &["html"],
            DefaultExport::Txt => &["txt"],
            DefaultExport::All => &["pdf", "html", "txt"],
        }
    }
}

/// Page size for the PDF export.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageSize {
    A4,
    Letter,
}

impl PageSize {
    pub fn code(self) -> &'static str {
        match self {
            PageSize::A4 => "a4",
            PageSize::Letter => "letter",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "letter" => PageSize::Letter,
            _ => PageSize::A4,
        }
    }

    /// `(width, height)` in millimetres.
    pub fn mm(self) -> (f32, f32) {
        match self {
            PageSize::A4 => (210.0, 297.0),
            PageSize::Letter => (215.9, 279.4),
        }
    }
}

/// Dark/light handling.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn code(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
            ThemeMode::System => "system",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" => ThemeMode::Light,
            "system" => ThemeMode::System,
            _ => ThemeMode::Dark,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    // Sprache & Theme
    pub lang: Option<Lang>,
    pub theme: ThemeMode,
    pub toc_open: bool,
    pub zoom: f32,

    // Dokument & Lesen
    pub text_scale: f32,
    pub line_spacing: f32,
    pub page_width: f32,
    pub show_images: bool,

    // Export
    pub default_export: DefaultExport,
    pub export_dir: Option<PathBuf>,
    pub html_dark: Option<bool>,
    pub embed_images: bool,
    pub pdf_page: PageSize,
    pub pdf_margin_mm: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: None,
            theme: ThemeMode::Dark,
            toc_open: true,
            zoom: 1.0,
            text_scale: 1.0,
            line_spacing: 1.55,
            page_width: 860.0,
            show_images: true,
            default_export: DefaultExport::All,
            export_dir: None,
            html_dark: None,
            embed_images: true,
            pdf_page: PageSize::A4,
            pdf_margin_mm: 20.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Persistence
// ---------------------------------------------------------------------------

pub fn config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(|d| PathBuf::from(d).join("LuxNotes").join("settings.txt"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|d| {
            PathBuf::from(d).join("Library/Application Support/LuxNotes/settings.txt")
        })
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if let Some(x) = std::env::var_os("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(x).join("LuxNotes").join("settings.txt"));
        }
        std::env::var_os("HOME")
            .map(|d| PathBuf::from(d).join(".config/LuxNotes/settings.txt"))
    }
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings::default();
        let Some(path) = config_path() else {
            return s;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return s;
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "lang" => s.lang = Lang::from_code(v),
                "theme" => s.theme = ThemeMode::from_code(v),
                "toc" => s.toc_open = v == "1",
                "zoom" => s.zoom = v.parse().unwrap_or(s.zoom),
                "text_scale" => s.text_scale = v.parse().unwrap_or(s.text_scale),
                "line_spacing" => s.line_spacing = v.parse().unwrap_or(s.line_spacing),
                "page_width" => s.page_width = v.parse().unwrap_or(s.page_width),
                "show_images" => s.show_images = v == "1",
                "export_default" => s.default_export = DefaultExport::from_code(v),
                "export_dir" => {
                    if !v.is_empty() {
                        s.export_dir = Some(PathBuf::from(v));
                    }
                }
                "html_dark" => {
                    s.html_dark = match v {
                        "1" => Some(true),
                        "0" => Some(false),
                        _ => None,
                    }
                }
                "embed_images" => s.embed_images = v == "1",
                "pdf_page" => s.pdf_page = PageSize::from_code(v),
                "pdf_margin" => s.pdf_margin_mm = v.parse().unwrap_or(s.pdf_margin_mm),
                _ => {}
            }
        }
        s.clamp();
        s
    }

    /// Keeps the values in a sensible range.
    pub fn clamp(&mut self) {
        self.zoom = self.zoom.clamp(0.6, 2.5);
        self.text_scale = self.text_scale.clamp(0.75, 1.8);
        self.line_spacing = self.line_spacing.clamp(1.1, 2.2);
        self.page_width = self.page_width.clamp(520.0, 1400.0);
        self.pdf_margin_mm = self.pdf_margin_mm.clamp(5.0, 50.0);
    }

    pub fn save(&self) {
        let Some(path) = config_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut out = String::new();
        out.push_str("# LuxNotes settings\n");
        if let Some(l) = self.lang {
            out.push_str(&format!("lang={}\n", l.code()));
        }
        out.push_str(&format!("theme={}\n", self.theme.code()));
        out.push_str(&format!("toc={}\n", if self.toc_open { 1 } else { 0 }));
        out.push_str(&format!("zoom={:.2}\n", self.zoom));
        out.push_str(&format!("text_scale={:.2}\n", self.text_scale));
        out.push_str(&format!("line_spacing={:.2}\n", self.line_spacing));
        out.push_str(&format!("page_width={:.0}\n", self.page_width));
        out.push_str(&format!(
            "show_images={}\n",
            if self.show_images { 1 } else { 0 }
        ));
        out.push_str(&format!("export_default={}\n", self.default_export.code()));
        if let Some(d) = &self.export_dir {
            out.push_str(&format!("export_dir={}\n", d.display()));
        }
        out.push_str(&format!(
            "html_dark={}\n",
            match self.html_dark {
                Some(true) => "1",
                Some(false) => "0",
                None => "auto",
            }
        ));
        out.push_str(&format!(
            "embed_images={}\n",
            if self.embed_images { 1 } else { 0 }
        ));
        out.push_str(&format!("pdf_page={}\n", self.pdf_page.code()));
        out.push_str(&format!("pdf_margin={:.0}\n", self.pdf_margin_mm));

        let _ = std::fs::write(&path, out);
    }
}
