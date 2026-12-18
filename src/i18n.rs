//! Mehrsprachigkeit: Deutsch, Englisch, Spanisch.
//!
//! Gleiche Struktur wie in `LuxPic/src/i18n.tsx`: `Lang` als abgeschlossene
//! Menge, `LANG_NAMES` für die Sprachwahl, `detect_lang()` für die
//! Systemsprache und eine Wörter-Tabelle, bei der jeder Schlüssel alle drei
//! Sprachen vorhalten muss — fehlt eine, kompiliert das Programm nicht.
//!
//! Die Auswahl wird in einer kleinen Konfigurationsdatei gemerkt.

use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
    Es,
}

/// Anzeigename in der Sprache selbst.
pub const LANG_NAMES: [(Lang, &str); 3] = [
    (Lang::De, "Deutsch"),
    (Lang::En, "English"),
    (Lang::Es, "Español"),
];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    pub fn from_code(s: &str) -> Option<Lang> {
        match s.trim().to_ascii_lowercase().as_str() {
            "de" => Some(Lang::De),
            "en" => Some(Lang::En),
            "es" => Some(Lang::Es),
            _ => None,
        }
    }
}

static LANG: Mutex<Lang> = Mutex::new(Lang::De);

pub fn lang() -> Lang {
    *LANG.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn set_lang(l: Lang) {
    *LANG.lock().unwrap_or_else(|e| e.into_inner()) = l;
}

/// Sets the language at startup: the stored choice, or the system language.
pub fn init(stored: Option<Lang>) {
    let l = stored.unwrap_or_else(detect_system_lang);
    *LANG.lock().unwrap_or_else(|e| e.into_inner()) = l;
}

/// Aus einem Locale-Tag (z. B. `de-DE`, `en-US`, `es-MX`) eine Sprache ableiten.
pub fn detect_lang(locale: &str) -> Lang {
    let l = locale.to_ascii_lowercase();
    if l.starts_with("en") {
        Lang::En
    } else if l.starts_with("es") {
        Lang::Es
    } else {
        Lang::De
    }
}

fn detect_system_lang() -> Lang {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() {
                return detect_lang(&v);
            }
        }
    }
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultLocaleName(buf: *mut u16, len: i32) -> i32;
        }
        let mut buf = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 1 {
            let s = String::from_utf16_lossy(&buf[..(n as usize - 1)]);
            return detect_lang(&s);
        }
    }
    Lang::De
}

// ---------------------------------------------------------------------------
// Wörterbuch
// ---------------------------------------------------------------------------

/// Schlüssel aller Oberflächentexte.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum K {
    // Menü / Werkzeugleiste
    MenuFile,
    MenuView,
    MenuExport,
    MenuLang,
    MenuMore,
    ActOpen,
    ActExit,
    ActExportPdf,
    ActExportHtml,
    ActExportTxt,
    ActExportAll,
    ActZoomReset,
    ActShortcuts,
    Mod,
    Shift,
    ViewRendered,
    ViewPlain,
    ViewSource,
    ViewToc,
    ViewDark,
    // Inhaltsverzeichnis
    TocTitle,
    TocEmpty,
    // Statusleiste
    Zoom,
    Count,
    // Meldungen
    MsgOpened,
    MsgExported,
    MsgExportFailed,
    MsgOpenFailed,
    MsgNoFile,
    MsgLinkOpened,
    // Willkommensseite
    WelcomeTagline,
    WelcomeOpen,
    WelcomeHintDrop,
    // Dateidialoge
    DialogOpenTitle,
    DialogExportTitle,
    FilterMarkdown,
    FilterAllFiles,
    // Bilder
    ImgMissing,
    // Hilfe
    HelpTitle,
    HelpClose,
    HelpOpen,
    HelpExport,
    HelpViews,
    HelpToc,
    HelpDark,
    HelpZoom,
    // Einstellungen
    ActSettings,
    SettingsTitle,
    SetSectionLang,
    SetSectionDoc,
    SetSectionExport,
    SetSectionInfo,
    SetLanguage,
    SetTheme,
    ThemeDark,
    ThemeLight,
    ThemeSystem,
    SetTocStart,
    SetTextScale,
    SetLineSpacing,
    SetPageWidth,
    SetShowImages,
    SetDefaultExport,
    SetExportDir,
    SetExportDirPick,
    SetExportDirAuto,
    SetHtmlDark,
    SetHtmlDarkAuto,
    SetEmbedImages,
    SetPdfPage,
    SetPdfMargin,
    SetReset,
    SetSaved,
    // Updates
    CurrentVersion,
    UpdateCheck,
    UpdateChecking,
    UpdateNone,
    UpdateAvailable,
    UpdateInstall,
    UpdateInstalling,
    UpdateDone,
    UpdateOpenRelease,
    UpdateFailed,
    UpdateNoAsset,
}

/// Übersetzt einen Schlüssel in der aktuell gewählten Sprache.
pub fn t(k: K) -> &'static str {
    let (de, en, es) = match k {
        // ------------------------------------------------------ Menü / Toolbar
        K::MenuFile => ("Datei", "File", "Archivo"),
        K::MenuView => ("Ansicht", "View", "Vista"),
        K::MenuExport => ("Export", "Export", "Exportar"),
        K::MenuLang => ("Sprache", "Language", "Idioma"),
        K::MenuMore => ("Mehr", "More", "Más"),
        K::ActOpen => ("Öffnen", "Open", "Abrir"),
        K::ActExit => ("Beenden", "Exit", "Salir"),
        K::ActExportPdf => ("Als PDF …", "As PDF …", "Como PDF …"),
        K::ActExportHtml => ("Als HTML …", "As HTML …", "Como HTML …"),
        K::ActExportTxt => ("Als Klartext …", "As plain text …", "Como texto plano …"),
        K::ActExportAll => ("Alle Formate", "All formats", "Todos los formatos"),
        K::ActZoomReset => ("Zoom zurücksetzen", "Reset zoom", "Restablecer zoom"),
        K::ActShortcuts => ("Tastaturkürzel", "Keyboard shortcuts", "Atajos de teclado"),
        K::Mod => ("Strg", "Ctrl", "Ctrl"),
        K::Shift => ("Umschalt", "Shift", "Mayús"),
        K::ViewRendered => ("Gerendert", "Rendered", "Renderizado"),
        K::ViewPlain => ("Klartext", "Plain text", "Texto plano"),
        K::ViewSource => ("Quelltext", "Source", "Código fuente"),
        K::ViewToc => ("Inhaltsverzeichnis", "Table of contents", "Índice"),
        K::ViewDark => ("Darkmode", "Dark mode", "Modo oscuro"),

        // ------------------------------------------------------------ Inhalt
        K::TocTitle => ("INHALT", "CONTENTS", "ÍNDICE"),
        K::TocEmpty => ("Keine Überschriften.", "No headings.", "Sin encabezados."),

        // ---------------------------------------------------------- Statusleiste
        K::Zoom => ("Zoom", "Zoom", "Zoom"),
        K::Count => (
            "{w} Wörter · {c} Zeichen",
            "{w} words · {c} characters",
            "{w} palabras · {c} caracteres",
        ),

        // ------------------------------------------------------------ Meldungen
        K::MsgOpened => ("{file} geöffnet — {n} Wörter", "{file} opened — {n} words", "{file} abierto — {n} palabras"),
        K::MsgExported => ("Exportiert: {list}", "Exported: {list}", "Exportado: {list}"),
        K::MsgExportFailed => ("Export fehlgeschlagen: {err}", "Export failed: {err}", "Error al exportar: {err}"),
        K::MsgOpenFailed => ("Fehler beim Öffnen: {err}", "Could not open file: {err}", "No se pudo abrir: {err}"),
        K::MsgNoFile => ("Keine Datei geöffnet.", "No file open.", "Ningún archivo abierto."),
        K::MsgLinkOpened => ("Link geöffnet: {url}", "Opened link: {url}", "Enlace abierto: {url}"),

        // -------------------------------------------------------- Willkommen
        K::WelcomeTagline => (
            "Markdown-Reader mit Export nach PDF, HTML und Klartext",
            "Markdown reader with PDF, HTML and plain text export",
            "Lector de Markdown con exportación a PDF, HTML y texto plano",
        ),
        K::WelcomeOpen => ("Markdown-Datei öffnen …", "Open a Markdown file …", "Abrir un archivo Markdown …"),
        K::WelcomeHintDrop => (
            "Du kannst .md-Dateien auch einfach hier hineinziehen.",
            "You can also just drop .md files here.",
            "También puedes soltar archivos .md aquí.",
        ),

        // -------------------------------------------------------- Dateidialoge
        K::DialogOpenTitle => ("Markdown-Datei öffnen", "Open Markdown file", "Abrir archivo Markdown"),
        K::DialogExportTitle => ("Speicherort wählen", "Choose destination", "Elegir destino"),
        K::FilterMarkdown => ("Markdown", "Markdown", "Markdown"),
        K::FilterAllFiles => ("Alle Dateien", "All files", "Todos los archivos"),

        // -------------------------------------------------------------- Bilder
        K::ImgMissing => (
            "[Bild nicht gefunden: {path}]",
            "[Image not found: {path}]",
            "[Imagen no encontrada: {path}]",
        ),

        // ---------------------------------------------------------------- Hilfe
        K::HelpTitle => ("Tastaturkürzel", "Keyboard shortcuts", "Atajos de teclado"),
        K::HelpClose => ("Schließen", "Close", "Cerrar"),
        K::HelpOpen => ("Datei öffnen", "Open a file", "Abrir un archivo"),
        K::HelpExport => ("Alle Formate exportieren", "Export all formats", "Exportar todos los formatos"),
        K::HelpViews => ("Gerendert / Klartext / Quelltext", "Rendered / plain text / source", "Renderizado / texto plano / código"),
        K::HelpToc => ("Inhaltsverzeichnis ein-/ausblenden", "Toggle table of contents", "Mostrar u ocultar el índice"),
        K::HelpDark => ("Darkmode umschalten", "Toggle dark mode", "Cambiar modo oscuro"),
        K::HelpZoom => (
            "Zoom vergrößern / verkleinern / zurücksetzen",
            "Zoom in / out / reset",
            "Acercar / alejar / restablecer",
        ),

        // ---------------------------------------------------------- Einstellungen
        K::ActSettings => ("Einstellungen", "Settings", "Configuración"),
        K::SettingsTitle => ("Einstellungen", "Settings", "Configuración"),
        K::SetSectionLang => ("Sprache & Theme", "Language & theme", "Idioma y tema"),
        K::SetSectionDoc => ("Dokument & Lesen", "Document & reading", "Documento y lectura"),
        K::SetSectionExport => ("Export", "Export", "Exportación"),
        K::SetSectionInfo => ("Info & Updates", "Info & updates", "Información y actualizaciones"),
        K::SetLanguage => ("Sprache", "Language", "Idioma"),
        K::SetTheme => ("Design", "Theme", "Tema"),
        K::ThemeDark => ("Dunkel", "Dark", "Oscuro"),
        K::ThemeLight => ("Hell", "Light", "Claro"),
        K::ThemeSystem => ("System", "System", "Sistema"),
        K::SetTocStart => (
            "Inhaltsverzeichnis anzeigen",
            "Show table of contents",
            "Mostrar el índice",
        ),
        K::SetTextScale => ("Schriftgröße", "Text size", "Tamaño del texto"),
        K::SetLineSpacing => ("Zeilenabstand", "Line spacing", "Interlineado"),
        K::SetPageWidth => ("Seitenbreite", "Page width", "Ancho de página"),
        K::SetShowImages => ("Bilder anzeigen", "Show images", "Mostrar imágenes"),
        K::SetDefaultExport => (
            "Standardformat",
            "Default format",
            "Formato predeterminado",
        ),
        K::SetExportDir => ("Zielordner", "Destination folder", "Carpeta de destino"),
        K::SetExportDirPick => ("Durchsuchen …", "Browse …", "Examinar …"),
        K::SetExportDirAuto => (
            "Neben der Markdown-Datei",
            "Next to the Markdown file",
            "Junto al archivo Markdown",
        ),
        K::SetHtmlDark => ("HTML-Design", "HTML theme", "Tema del HTML"),
        K::SetHtmlDarkAuto => (
            "Wie in der Anwendung",
            "Same as the app",
            "Igual que la aplicación",
        ),
        K::SetEmbedImages => ("Bilder einbetten", "Embed images", "Insertar imágenes"),
        K::SetPdfPage => ("Seitenformat", "Page size", "Tamaño de página"),
        K::SetPdfMargin => ("Rand", "Margin", "Margen"),
        K::SetReset => ("Zurücksetzen", "Reset", "Restablecer"),
        K::SetSaved => (
            "Einstellungen gespeichert",
            "Settings saved",
            "Configuración guardada",
        ),

        // -------------------------------------------------------------- Updates
        K::CurrentVersion => ("Installierte Version", "Installed version", "Versión instalada"),
        K::UpdateCheck => ("Nach Updates suchen", "Check for updates", "Buscar actualizaciones"),
        K::UpdateChecking => ("Wird gesucht …", "Checking …", "Buscando …"),
        K::UpdateNone => (
            "Du verwendest die neueste Version ({v})",
            "You are on the latest version ({v})",
            "Tienes la última versión ({v})",
        ),
        K::UpdateAvailable => (
            "Version {v} ist verfügbar",
            "Version {v} is available",
            "La versión {v} está disponible",
        ),
        K::UpdateInstall => ("Jetzt installieren", "Install now", "Instalar ahora"),
        K::UpdateInstalling => ("Wird installiert …", "Installing …", "Instalando …"),
        K::UpdateDone => (
            "Update geladen — die Anwendung wird neu gestartet",
            "Update downloaded — the app will restart",
            "Actualización descargada — la aplicación se reiniciará",
        ),
        K::UpdateOpenRelease => (
            "Release-Seite öffnen",
            "Open release page",
            "Abrir página de la versión",
        ),
        K::UpdateFailed => (
            "Update-Suche fehlgeschlagen: {err}",
            "Update check failed: {err}",
            "Error al buscar: {err}",
        ),
        K::UpdateNoAsset => (
            "Diese Version enthält keine ausführbare Datei",
            "This release contains no executable",
            "Esta versión no contiene un ejecutable",
        ),
    };

    match lang() {
        Lang::De => de,
        Lang::En => en,
        Lang::Es => es,
    }
}

/// Wie [`t`], aber mit `{name}`-Platzhaltern.
pub fn tf(k: K, args: &[(&str, &str)]) -> String {
    let mut s = t(k).to_string();
    for (key, value) in args {
        s = s.replace(&format!("{{{key}}}"), value);
    }
    s
}
