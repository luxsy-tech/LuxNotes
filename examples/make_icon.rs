//! Regenerates the application icon from the vector source `assets/icon.svg`.
//!
//! ```bash
//! cargo run --example make_icon
//! ```
//!
//! Produces `assets/icon.png` (1024×1024 master) and `assets/icon.ico`
//! (the usual Windows shell sizes). The PNG is also embedded into the
//! executable so the window and taskbar show the same icon.

use std::path::PathBuf;

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::imageops::FilterType;
use image::{ExtendedColorType, ImageEncoder, RgbaImage};

const MASTER: u32 = 1024;
const ICO_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let svg = std::fs::read(assets.join("icon.svg")).expect("read assets/icon.svg");

    let opt = usvg::Options::default();
    // The icon has no text and references no external images, so the default
    // (font-less) resolvers are all that is needed.
    let resolvers = usvg::Resolvers::default();
    let tree = usvg::Tree::from_data(&svg, &opt, &resolvers).expect("parse assets/icon.svg");

    let master = rasterize(&tree, MASTER, MASTER);

    // ---- master PNG --------------------------------------------------
    let png = encode_png(&master);
    std::fs::write(assets.join("icon.png"), &png).expect("write assets/icon.png");

    // ---- ICO: the master is downscaled, then each size is stored as PNG.
    //      PNG-compressed entries are supported since Windows Vista and keep
    //      the alpha channel of the rounded corners intact.
    let mut frames = Vec::with_capacity(ICO_SIZES.len());
    for size in ICO_SIZES {
        let img = if size == MASTER {
            master.clone()
        } else {
            image::imageops::resize(&master, size, size, FilterType::Lanczos3)
        };
        let bytes = img.as_raw();
        let frame = IcoFrame::as_png(bytes, size, size, ExtendedColorType::Rgba8)
            .expect("build ico frame");
        frames.push(frame);
    }
    let file = std::fs::File::create(assets.join("icon.ico")).expect("create assets/icon.ico");
    IcoEncoder::new(file)
        .encode_images(&frames)
        .expect("write assets/icon.ico");

    println!(
        "wrote {} and {} ({} bytes)",
        assets.join("icon.png").display(),
        assets.join("icon.ico").display(),
        std::fs::metadata(assets.join("icon.ico")).map(|m| m.len()).unwrap_or(0)
    );
}

/// Rasterises the SVG at the requested size and un-premultiplies the alpha
/// channel (tiny-skia works premultiplied, image viewers expect straight alpha).
fn rasterize(tree: &usvg::Tree, width: u32, height: u32) -> RgbaImage {
    let mut pixmap = tiny_skia::Pixmap::new(width, height).expect("allocate pixmap");
    let sx = width as f32 / tree.size().width();
    let sy = height as f32 / tree.size().height();
    resvg::render(
        tree,
        tiny_skia::Transform::from_scale(sx, sy),
        &mut pixmap.as_mut(),
    );

    let mut data = pixmap.take();
    for px in data.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for channel in &mut px[..3] {
                *channel = (((*channel as u32) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    RgbaImage::from_raw(width, height, data).expect("rgba buffer")
}

fn encode_png(img: &RgbaImage) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut out);
    image::codecs::png::PngEncoder::new(&mut cursor)
        .write_image(img.as_raw(), img.width(), img.height(), ExtendedColorType::Rgba8)
        .expect("encode png");
    out
}
