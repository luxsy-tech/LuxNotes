//! Embeds the application icon and version metadata into the Windows
//! executable so Explorer and the taskbar show the LuxNotes icon instead of
//! the generic one.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "LuxNotes");
    res.set("FileDescription", "LuxNotes - Markdown-Reader und Exporter");
    res.set("OriginalFilename", "luxnotes.exe");
    res.set("InternalName", "luxnotes");
    res.set("LegalCopyright", "LuxNotes");
    res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
    res.set("FileVersion", env!("CARGO_PKG_VERSION"));

    if let Err(e) = res.compile() {
        // Do not break the build on machines without the Windows SDK: the app
        // still works, it just keeps the generic executable icon.
        println!("cargo:warning=could not embed Windows resources: {e}");
    }
}
