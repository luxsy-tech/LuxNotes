//! Locates usable TrueType fonts for the PDF exporter.
//!
//! Order of preference:
//!   1. a `fonts/` directory next to the executable or the working directory,
//!   2. the platform's system font directory.
//!
//! Styles that cannot be found fall back to a neighbouring style so exporting
//! never fails just because a bold or italic variant is missing.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Regular,
    Bold,
    Italic,
    BoldItalic,
    Mono,
    MonoBold,
}

pub struct FontSet {
    pub regular: Vec<u8>,
    pub bold: Vec<u8>,
    pub italic: Vec<u8>,
    pub bold_italic: Vec<u8>,
    pub mono: Vec<u8>,
    pub mono_bold: Vec<u8>,
}

/// Candidate file names per style, most preferred first.
const REGULAR: &[&str] = &[
    "segoeui.ttf",
    "calibri.ttf",
    "verdana.ttf",
    "tahoma.ttf",
    "arial.ttf",
    "DejaVuSans.ttf",
    "LiberationSans-Regular.ttf",
    "NotoSans-Regular.ttf",
    "FreeSans.ttf",
];
const BOLD: &[&str] = &[
    "seguisb.ttf",
    "calibrib.ttf",
    "verdanab.ttf",
    "tahomabd.ttf",
    "arialbd.ttf",
    "DejaVuSans-Bold.ttf",
    "LiberationSans-Bold.ttf",
    "NotoSans-Bold.ttf",
    "FreeSansBold.ttf",
];
const ITALIC: &[&str] = &[
    "segoeuii.ttf",
    "calibrii.ttf",
    "verdanai.ttf",
    "ariali.ttf",
    "DejaVuSans-Oblique.ttf",
    "DejaVuSans-Italic.ttf",
    "LiberationSans-Italic.ttf",
    "NotoSans-Italic.ttf",
    "FreeSansOblique.ttf",
];
const BOLD_ITALIC: &[&str] = &[
    "seguisbi.ttf",
    "calibriz.ttf",
    "verdanaz.ttf",
    "arialbi.ttf",
    "DejaVuSans-BoldOblique.ttf",
    "DejaVuSans-BoldItalic.ttf",
    "LiberationSans-BoldItalic.ttf",
    "NotoSans-BoldItalic.ttf",
];
const MONO: &[&str] = &[
    "consola.ttf",
    "lucon.ttf",
    "cour.ttf",
    "DejaVuSansMono.ttf",
    "LiberationMono-Regular.ttf",
    "NotoSansMono-Regular.ttf",
    "FreeMono.ttf",
];
const MONO_BOLD: &[&str] = &[
    "consolab.ttf",
    "courbd.ttf",
    "DejaVuSansMono-Bold.ttf",
    "LiberationMono-Bold.ttf",
    "NotoSansMono-Bold.ttf",
    "FreeMonoBold.ttf",
];

fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    // 1. local `fonts/` folders
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("fonts"));
        }
    }
    dirs.push(PathBuf::from("fonts"));

    // 2. system fonts
    #[cfg(windows)]
    {
        if let Ok(windir) = std::env::var("WINDIR") {
            dirs.push(Path::new(&windir).join("Fonts"));
        }
        dirs.push(PathBuf::from("C:\\Windows\\Fonts"));
    }
    #[cfg(target_os = "linux")]
    {
        dirs.push(PathBuf::from("/usr/share/fonts"));
        dirs.push(PathBuf::from("/usr/local/share/fonts"));
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(Path::new(&home).join(".local/share/fonts"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/System/Library/Fonts"));
        dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
        dirs.push(PathBuf::from("/Library/Fonts"));
    }

    dirs
}

/// Looks for `name` in `dir` and, if that fails, in every subdirectory one
/// level down (covers layouts like `/usr/share/fonts/truetype/dejavu/`).
fn find_in(dir: &Path, name: &str) -> Option<PathBuf> {
    let direct = dir.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let candidate = p.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
            // one more level for layouts like .../truetype/dejavu/
            if let Ok(sub) = std::fs::read_dir(&p) {
                for s in sub.flatten() {
                    let sp = s.path();
                    if sp.is_dir() {
                        let c = sp.join(name);
                        if c.is_file() {
                            return Some(c);
                        }
                    }
                }
            }
        }
    }
    None
}

fn find(candidates: &[&str]) -> Option<PathBuf> {
    for dir in search_dirs() {
        for name in candidates {
            if let Some(p) = find_in(&dir, name) {
                return Some(p);
            }
        }
    }
    None
}

fn load(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("cannot read font {}: {e}", path.display()))
}

/// Loads a full font set. Returns an error only when no body font can be found
/// at all; missing variants fall back to the closest available one.
pub fn load_fonts() -> Result<FontSet, String> {
    let regular_path = find(REGULAR)
        .ok_or_else(|| "no usable font found (tried a local ./fonts folder and the system font directories)".to_string())?;

    let regular = load(&regular_path)?;
    let bold_path = find(BOLD).unwrap_or_else(|| regular_path.clone());
    let italic_path = find(ITALIC).unwrap_or_else(|| regular_path.clone());
    let bold_italic_path = find(BOLD_ITALIC)
        .or_else(|| find(BOLD))
        .unwrap_or_else(|| regular_path.clone());
    let mono_path = find(MONO).unwrap_or_else(|| regular_path.clone());
    let mono_bold_path = find(MONO_BOLD).unwrap_or_else(|| mono_path.clone());

    let bold = load(&bold_path)?;
    let italic = load(&italic_path)?;
    let bold_italic = load(&bold_italic_path)?;
    let mono = load(&mono_path)?;
    let mono_bold = load(&mono_bold_path)?;

    Ok(FontSet {
        regular,
        bold,
        italic,
        bold_italic,
        mono,
        mono_bold,
    })
}
