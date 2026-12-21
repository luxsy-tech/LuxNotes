//! Markdown -> PDF via `printpdf`, with a small hand-rolled layout engine.
//!
//! The engine works from the same AST as the screen renderer. It measures text
//! with `ttf-parser`, breaks lines greedily and paginates automatically.
//!
//! printpdf 0.14 builds a PDF out of a list of content-stream [`Op`]erators per
//! page instead of a "current layer" you draw onto, so every drawing primitive
//! here emits operators into `Writer::ops`. When a page is full the operators
//! are wrapped in a [`PdfPage`] and a new page is started.

use std::path::{Path, PathBuf};

use printpdf::{
    Actions, BorderArray, Color, ColorArray, FontId, HighlightingMode, ImageOptimizationOptions,
    Line, LinePoint, LinkAnnotation, Mm, Op, PaintMode, ParsedFont, PdfDocument, PdfFontHandle,
    PdfPage, PdfSaveOptions, Point, Polygon, PolygonRing, Pt, RawImage, RawImageData,
    RawImageFormat, Rect, Rgb, TextItem, WindingOrder, XObjectTransform,
};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

use crate::fonts::{load_fonts, Face};
use crate::markdown::ast::{plain, Block, Document, Inline};

const PT_TO_MM: f32 = 25.4 / 72.0;

/// Millimeters to points â€” `Rect` and `Pt` based fields want points.
fn mm(v: f32) -> Pt {
    Pt(v * 72.0 / 25.4)
}

const BODY_SIZE: f32 = 11.0;
const BODY: [f32; 3] = [0.11, 0.13, 0.16];
const HEADING: [f32; 3] = [0.07, 0.09, 0.12];
const MUTED: [f32; 3] = [0.37, 0.40, 0.45];
const LINK: [f32; 3] = [0.05, 0.35, 0.78];
const CODE_FG: [f32; 3] = [0.16, 0.18, 0.22];
const CODE_BG: [f32; 3] = [0.955, 0.963, 0.972];
const RULE: [f32; 3] = [0.82, 0.84, 0.87];

#[derive(Clone)]
pub struct PdfOptions {
    pub title: String,
    pub author: String,
    pub base_dir: Option<PathBuf>,
    pub page_w: f32,
    pub page_h: f32,
    pub margin: f32,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            title: String::new(),
            author: String::new(),
            base_dir: None,
            page_w: 210.0,
            page_h: 297.0,
            margin: 20.0,
        }
    }
}

pub fn to_pdf(doc: &Document, opts: &PdfOptions) -> Result<Vec<u8>, String> {
    let set = load_fonts()?;
    let mut w = Writer::new((*opts).clone(), set)?;
    w.render_blocks(&doc.blocks, w.opts.margin, w.content_width());
    w.finish()
}

// ---------------------------------------------------------------------------
// Styles, runs and segments
// ---------------------------------------------------------------------------

impl Default for Face {
    fn default() -> Self {
        Face::Regular
    }
}

#[derive(Clone, PartialEq, Default)]
struct Style {
    face: Face,
    size: f32,
    color: [f32; 3],
    link: Option<String>,
    underline: bool,
    strike: bool,
}

#[derive(Clone)]
struct Run {
    text: String,
    style: Style,
}

enum Seg {
    Text(Vec<Run>),
    Image { dest: String, alt: String },
}

struct Atom {
    text: String,
    w: f32,
    style: Style,
    space: bool,
}

fn italic_face(f: Face) -> Face {
    match f {
        Face::Regular => Face::Italic,
        Face::Bold => Face::BoldItalic,
        Face::Mono => Face::Mono,
        Face::MonoBold => Face::MonoBold,
        other => other,
    }
}

fn bold_face(f: Face) -> Face {
    match f {
        Face::Regular => Face::Bold,
        Face::Italic => Face::BoldItalic,
        Face::Mono => Face::MonoBold,
        other => other,
    }
}

// ---------------------------------------------------------------------------
// Inline -> segments
// ---------------------------------------------------------------------------

struct Flattener {
    segs: Vec<Seg>,
}

impl Flattener {
    fn push(&mut self, text: &str, style: &Style) {
        if text.is_empty() {
            return;
        }
        match self.segs.last_mut() {
            Some(Seg::Text(runs)) if runs.last().map(|r| &r.style) == Some(style) => {
                runs.last_mut().unwrap().text.push_str(text);
            }
            Some(Seg::Text(runs)) => runs.push(Run {
                text: text.to_string(),
                style: style.clone(),
            }),
            _ => self.segs.push(Seg::Text(vec![Run {
                text: text.to_string(),
                style: style.clone(),
            }])),
        }
    }

    fn inlines(&mut self, inlines: &[Inline], style: &Style) {
        for i in inlines {
            match i {
                Inline::Text(t) => self.push(t, style),
                Inline::Code(t) => {
                    let s = Style {
                        face: Face::Mono,
                        size: style.size * 0.92,
                        color: CODE_FG,
                        ..style.clone()
                    };
                    self.push(t, &s);
                }
                Inline::Emph(k) => {
                    let s = Style {
                        face: italic_face(style.face),
                        ..style.clone()
                    };
                    self.inlines(k, &s);
                }
                Inline::Strong(k) => {
                    let s = Style {
                        face: bold_face(style.face),
                        ..style.clone()
                    };
                    self.inlines(k, &s);
                }
                Inline::Strike(k) => {
                    let s = Style {
                        strike: true,
                        ..style.clone()
                    };
                    self.inlines(k, &s);
                }
                Inline::Link {
                    dest, children, ..
                } => {
                    let s = Style {
                        color: LINK,
                        underline: true,
                        link: Some(dest.clone()),
                        ..style.clone()
                    };
                    self.inlines(children, &s);
                }
                Inline::Image { dest, alt, .. } => {
                    self.segs.push(Seg::Image {
                        dest: dest.clone(),
                        alt: plain(alt),
                    });
                }
                Inline::SoftBreak => self.push(" ", style),
                Inline::HardBreak => self.push("\n", style),
                Inline::Html(h) => self.push(&strip_tags(h), style),
                Inline::FootnoteRef(l) => self.push(&format!("[{l}]"), style),
            }
        }
    }
}

fn flatten(inlines: &[Inline], base: &Style) -> Vec<Seg> {
    let mut f = Flattener { segs: Vec::new() };
    f.inlines(inlines, base);
    f.segs
}

// ---------------------------------------------------------------------------
// Font metrics
// ---------------------------------------------------------------------------

/// One typeface: the id printpdf uses to reference it, the raw file bytes
/// (kept so the layout can measure text), and the measurement helpers.
///
/// `skrifa` (Google Fonts' fontations) does the measuring; it borrows the
/// bytes instead of copying them, so the face lives as long as this struct.
struct FaceRes {
    id: FontId,
    data: Vec<u8>,
}

impl FaceRes {
    fn new(id: FontId, data: Vec<u8>) -> Result<Self, String> {
        // Fail early on a font we cannot read.
        FontRef::from_index(&data, 0).map_err(|e| format!("unreadable font: {e:?}"))?;
        Ok(Self { id, data })
    }

    fn font(&self) -> FontRef<'_> {
        // Checked in `new`.
        FontRef::from_index(&self.data, 0).expect("font parsed once already")
    }

    /// Advance width of `text` in points at the given font size.
    fn width(&self, text: &str, size: f32) -> f32 {
        let font = self.font();
        let charmap = font.charmap();
        let glyphs = font.glyph_metrics(Size::new(size), LocationRef::default());
        let mut total = 0.0f32;
        for c in text.chars() {
            if let Some(gid) = charmap.map(c) {
                total += glyphs.advance_width(gid).unwrap_or(0.0);
            }
        }
        total
    }

    /// Ascender height in points at the given font size.
    fn ascent(&self, size: f32) -> f32 {
        self.font()
            .metrics(Size::new(size), LocationRef::default())
            .ascent
    }
}

// ---------------------------------------------------------------------------
// Writer
// ---------------------------------------------------------------------------

struct Writer {
    doc: PdfDocument,
    /// Finished pages, in order.
    pages: Vec<PdfPage>,
    /// Operators of the page being built.
    ops: Vec<Op>,
    /// Cursor from the top of the page, in millimeters.
    y: f32,
    opts: PdfOptions,
    f_regular: FaceRes,
    f_bold: FaceRes,
    f_italic: FaceRes,
    f_bold_italic: FaceRes,
    f_mono: FaceRes,
    f_mono_bold: FaceRes,
}

impl Writer {
    fn new(opts: PdfOptions, set: crate::fonts::FontSet) -> Result<Self, String> {
        let mut doc = PdfDocument::new(&opts.title);
        doc.metadata.info.author = opts.author.clone();
        let mut fw = Vec::new();

        let mut mk = |bytes: Vec<u8>| -> Result<FaceRes, String> {
            let parsed = ParsedFont::from_bytes(&bytes, 0, &mut fw)
                .ok_or_else(|| "cannot parse font".to_string())?;
            let id = doc.add_font(&parsed);
            FaceRes::new(id, bytes)
        };

        let f_regular = mk(set.regular)?;
        let f_bold = mk(set.bold)?;
        let f_italic = mk(set.italic)?;
        let f_bold_italic = mk(set.bold_italic)?;
        let f_mono = mk(set.mono)?;
        let f_mono_bold = mk(set.mono_bold)?;

        let y = opts.page_h - opts.margin;
        Ok(Self {
            doc,
            pages: Vec::new(),
            ops: Vec::new(),
            y,
            opts,
            f_regular,
            f_bold,
            f_italic,
            f_bold_italic,
            f_mono,
            f_mono_bold,
        })
    }

    fn face(&self, f: Face) -> &FaceRes {
        match f {
            Face::Regular => &self.f_regular,
            Face::Bold => &self.f_bold,
            Face::Italic => &self.f_italic,
            Face::BoldItalic => &self.f_bold_italic,
            Face::Mono => &self.f_mono,
            Face::MonoBold => &self.f_mono_bold,
        }
    }

    fn content_width(&self) -> f32 {
        self.opts.page_w - 2.0 * self.opts.margin
    }

    fn op(&mut self, o: Op) {
        self.ops.push(o);
    }

    fn new_page(&mut self) {
        let ops = std::mem::take(&mut self.ops);
        self.pages
            .push(PdfPage::new(Mm(self.opts.page_w), Mm(self.opts.page_h), ops));
        self.y = self.opts.page_h - self.opts.margin;
    }

    fn ensure(&mut self, h: f32) {
        if self.y - h < self.opts.margin {
            self.new_page();
        }
    }

    fn measure(&self, text: &str, style: &Style) -> f32 {
        self.face(style.face).width(text, style.size) * PT_TO_MM
    }

    fn rgb(col: [f32; 3]) -> Color {
        Color::Rgb(Rgb {
            r: col[0],
            g: col[1],
            b: col[2],
            icc_profile: None,
        })
    }

    // -- text ---------------------------------------------------------------

    /// Draws one already-positioned text run at a baseline.
    fn show_text(&mut self, text: &str, style: &Style, x: f32, baseline: f32) {
        if text.is_empty() {
            return;
        }
        let font = PdfFontHandle::External(self.face(style.face).id.clone());
        self.op(Op::SetFillColor {
            col: Self::rgb(style.color),
        });
        self.op(Op::StartTextSection);
        self.op(Op::SetFont {
            font,
            size: Pt(style.size),
        });
        self.op(Op::SetTextCursor {
            pos: Point::new(Mm(x), Mm(baseline)),
        });
        self.op(Op::ShowText {
            items: vec![TextItem::Text(text.to_string())],
        });
        self.op(Op::EndTextSection);
    }

    /// Draws a single already-wrapped line at the current `y` (top of line box).
    fn draw_line(&mut self, runs: &[Run], x_left: f32) {
        if runs.is_empty() {
            return;
        }
        let size = runs.iter().map(|r| r.style.size).fold(0.0f32, f32::max);
        let ascent = self.face(runs[0].style.face).ascent(size) * PT_TO_MM;
        let baseline = self.y - ascent;

        let mut x = x_left;
        for r in runs {
            let w_mm = self.measure(&r.text, &r.style);
            self.show_text(&r.text, &r.style, x, baseline);

            if r.style.underline {
                let yy = baseline + 0.7;
                self.stroke_line(x, yy, x + w_mm, yy, r.style.color, 0.35);
            }
            if r.style.strike {
                let yy = baseline + r.style.size * PT_TO_MM * 0.32;
                self.stroke_line(x, yy, x + w_mm, yy, r.style.color, 0.35);
            }
            if let Some(url) = r.style.link.clone() {
                let top = baseline + r.style.size * PT_TO_MM * 0.36;
                let bottom = baseline - r.style.size * PT_TO_MM * 0.22;
                self.op(Op::LinkAnnotation {
                    link: LinkAnnotation {
                        rect: Rect::from_xywh(
                            mm(x),
                            mm(bottom),
                            mm(w_mm),
                            mm(top - bottom),
                        ),
                        actions: Actions::uri(url),
                        border: BorderArray::default(),
                        color: ColorArray::default(),
                        highlighting: HighlightingMode::default(),
                        contents: None,
                    },
                });
            }
            x += w_mm;
        }
    }

    // -- graphics -----------------------------------------------------------

    fn stroke_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: [f32; 3], thickness: f32) {
        self.op(Op::SetOutlineColor {
            col: Self::rgb(color),
        });
        self.op(Op::SetOutlineThickness {
            pt: Pt(thickness / PT_TO_MM),
        });
        self.op(Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(x1), Mm(y1)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(x2), Mm(y2)),
                        bezier: false,
                    },
                ],
                is_closed: false,
            },
        });
    }

    fn fill_rect(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: [f32; 3]) {
        self.op(Op::SetFillColor {
            col: Self::rgb(color),
        });
        self.op(Op::DrawRectangle {
            rectangle: Rect {
                x: mm(x1),
                y: mm(y1),
                width: mm(x2 - x1),
                height: mm(y2 - y1),
                mode: Some(PaintMode::Fill),
                winding_order: None,
            },
        });
    }

    fn stroke_rect(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: [f32; 3], thickness: f32) {
        self.op(Op::SetOutlineColor {
            col: Self::rgb(color),
        });
        self.op(Op::SetOutlineThickness {
            pt: Pt(thickness / PT_TO_MM),
        });
        self.op(Op::DrawRectangle {
            rectangle: Rect {
                x: mm(x1),
                y: mm(y1),
                width: mm(x2 - x1),
                height: mm(y2 - y1),
                mode: Some(PaintMode::Stroke),
                winding_order: None,
            },
        });
    }

    // -- layout -------------------------------------------------------------

    /// Greedily breaks `runs` into lines no wider than `max_w` (mm).
    fn wrap_runs(&self, runs: &[Run], max_w: f32) -> Vec<Vec<Run>> {
        // 1) atoms, split into groups at hard line breaks
        let mut groups: Vec<Vec<Atom>> = vec![Vec::new()];
        for run in runs {
            for (i, part) in run.text.split('\n').enumerate() {
                if i > 0 {
                    groups.push(Vec::new());
                }
                if part.is_empty() {
                    continue;
                }
                let g = groups.last_mut().unwrap();
                for (text, is_space) in split_tokens(part) {
                    let w = self.measure(text, &run.style);
                    g.push(Atom {
                        text: text.to_string(),
                        w,
                        style: run.style.clone(),
                        space: is_space,
                    });
                }
            }
        }
        while groups.len() > 1 && groups.last().map(|g| g.is_empty()).unwrap_or(false) {
            groups.pop();
        }

        // 2) greedy wrap
        let mut lines: Vec<Vec<Run>> = Vec::new();
        for group in groups {
            if group.is_empty() {
                lines.push(Vec::new());
                continue;
            }
            let mut cur: Vec<Atom> = Vec::new();
            let mut cur_w = 0.0f32;
            for atom in group {
                if atom.space {
                    if cur.is_empty() {
                        continue;
                    }
                    cur_w += atom.w;
                    cur.push(atom);
                } else {
                    if !cur.is_empty() && cur_w + atom.w > max_w {
                        while cur.last().map(|a| a.space).unwrap_or(false) {
                            cur.pop();
                        }
                        lines.push(atoms_to_runs(std::mem::take(&mut cur)));
                        cur_w = 0.0;
                    }
                    cur_w += atom.w;
                    cur.push(atom);
                }
            }
            while cur.last().map(|a| a.space).unwrap_or(false) {
                cur.pop();
            }
            lines.push(atoms_to_runs(cur));
        }
        lines
    }

    fn render_blocks(&mut self, blocks: &[Block], x_left: f32, width: f32) {
        for b in blocks {
            self.render_block(b, x_left, width);
        }
    }

    fn render_block(&mut self, b: &Block, x_left: f32, width: f32) {
        match b {
            Block::Paragraph(inlines) => {
                let style = Style {
                    face: Face::Regular,
                    size: BODY_SIZE,
                    color: BODY,
                    ..Default::default()
                };
                let segs = flatten(inlines, &style);
                self.render_segs(&segs, x_left, width, 1.55);
                self.y -= 2.6;
            }

            Block::Heading { level, inlines } => {
                let (size, rule) = match level {
                    1 => (21.0, true),
                    2 => (16.0, true),
                    3 => (13.0, false),
                    4 => (11.5, false),
                    5 => (11.0, false),
                    _ => (10.5, false),
                };
                let style = Style {
                    face: Face::Bold,
                    size,
                    color: HEADING,
                    ..Default::default()
                };
                self.y -= 3.2;
                let segs = flatten(inlines, &style);
                self.render_segs(&segs, x_left, width, 1.25);
                if rule {
                    self.ensure(2.0);
                    let yl = self.y - 1.2;
                    self.stroke_line(x_left, yl, x_left + width, yl, RULE, 0.6);
                    self.y -= 1.0;
                }
                self.y -= 2.6;
            }

            Block::CodeBlock { code, .. } => {
                self.render_code(code, x_left, width);
                self.y -= 3.0;
            }

            Block::Quote(inner) => {
                let top_before = self.y;
                let indent = 6.0;
                self.render_blocks(inner, x_left + indent, width - indent);
                let y_bottom = self.y.max(self.opts.margin + 1.0);
                if top_before > y_bottom {
                    self.stroke_line(
                        x_left + 1.6,
                        y_bottom + 1.0,
                        x_left + 1.6,
                        top_before - 1.0,
                        RULE,
                        1.6,
                    );
                }
                self.y -= 2.4;
            }

            Block::List {
                ordered,
                start,
                items,
            } => {
                let mut n = *start;
                for item in items {
                    let marker = if *ordered {
                        let m = format!("{n}.");
                        n += 1;
                        m
                    } else {
                        "â€¢".to_string()
                    };
                    self.render_item(item, &marker, x_left, width);
                }
                self.y -= 1.6;
            }

            Block::Rule => {
                self.ensure(6.0);
                self.y -= 3.0;
                let yl = self.y;
                self.stroke_line(x_left, yl, x_left + width, yl, RULE, 0.7);
                self.y -= 3.0;
            }

            Block::Table { aligns, head, rows } => {
                self.render_table(aligns, head, rows, x_left, width);
                self.y -= 3.0;
            }

            Block::Html(html) => {
                let text = strip_tags(html);
                if !text.trim().is_empty() {
                    let style = Style {
                        face: Face::Regular,
                        size: BODY_SIZE,
                        color: MUTED,
                        ..Default::default()
                    };
                    let runs = vec![Run {
                        text: text.trim().to_string(),
                        style,
                    }];
                    self.render_runs(&runs, x_left, width, 1.55);
                }
            }

            Block::FootnoteDef { label, blocks } => {
                let style = Style {
                    face: Face::Italic,
                    size: 9.5,
                    color: MUTED,
                    ..Default::default()
                };
                let runs = vec![Run {
                    text: format!("[{label}] "),
                    style: Style {
                        face: Face::BoldItalic,
                        ..style
                    },
                }];
                self.render_runs(&runs, x_left + 4.0, width - 4.0, 1.45);
                self.render_blocks(blocks, x_left + 4.0, width - 4.0);
                self.y -= 1.6;
            }
        }
    }

    fn render_item(
        &mut self,
        item: &crate::markdown::ast::ListItem,
        marker: &str,
        x_left: f32,
        width: f32,
    ) {
        let style = Style {
            face: Face::Regular,
            size: BODY_SIZE,
            color: BODY,
            ..Default::default()
        };
        let line_h = BODY_SIZE * 1.55 * PT_TO_MM;
        let ascent = self.face(Face::Regular).ascent(BODY_SIZE) * PT_TO_MM;

        let is_bullet = marker == "â€¢";
        let marker_style = Style {
            face: Face::Bold,
            ..style.clone()
        };
        let marker_w = if is_bullet {
            4.8
        } else {
            self.measure(marker, &marker_style) + 1.8
        };
        let check_w = if item.checked.is_some() { 5.4 } else { 0.0 };

        let indent = marker_w + check_w;
        let inner_x = x_left + indent;
        let inner_w = (width - indent).max(20.0);

        self.ensure(line_h);
        let baseline = self.y - ascent;
        let mid_y = self.y - line_h * 0.62;

        if is_bullet {
            self.draw_bullet(x_left + 1.2, mid_y, 0.85, BODY);
        } else {
            self.show_text(marker, &marker_style, x_left, baseline);
        }

        if let Some(checked) = item.checked {
            self.draw_checkbox(x_left + marker_w + 0.4, mid_y - 1.4, 3.2, checked);
        }

        if item.blocks.is_empty() {
            self.y -= line_h;
            return;
        }

        // The marker sits on the same line as the first content line, so the
        // cursor is deliberately *not* advanced here.
        for blk in &item.blocks {
            match blk {
                Block::Paragraph(inlines) => {
                    let segs = flatten(inlines, &style);
                    self.render_segs(&segs, inner_x, inner_w, 1.55);
                }
                other => self.render_block(other, inner_x, inner_w),
            }
        }
    }

    /// Draws a filled round bullet.
    fn draw_bullet(&mut self, cx: f32, cy: f32, r: f32, color: [f32; 3]) {
        const N: usize = 20;
        let points: Vec<LinePoint> = (0..N)
            .map(|i| {
                let a = i as f32 / N as f32 * std::f32::consts::TAU;
                LinePoint {
                    p: Point::new(Mm(cx + r * a.cos()), Mm(cy + r * a.sin())),
                    bezier: false,
                }
            })
            .collect();
        self.op(Op::SetFillColor {
            col: Self::rgb(color),
        });
        self.op(Op::DrawPolygon {
            polygon: Polygon {
                rings: vec![PolygonRing { points }],
                mode: PaintMode::Fill,
                winding_order: WindingOrder::NonZero,
            },
        });
    }

    /// Draws a task-list checkbox, optionally ticked.
    fn draw_checkbox(&mut self, x: f32, y_bottom: f32, size: f32, checked: bool) {
        self.stroke_rect(
            x,
            y_bottom,
            x + size,
            y_bottom + size,
            [0.45, 0.48, 0.53],
            0.6,
        );
        if checked {
            let tick = [0.10, 0.42, 0.22];
            let (x1, y1) = (x + size * 0.20, y_bottom + size * 0.52);
            let (x2, y2) = (x + size * 0.42, y_bottom + size * 0.24);
            let (x3, y3) = (x + size * 0.80, y_bottom + size * 0.78);
            self.stroke_line(x1, y1, x2, y2, tick, 1.1);
            self.stroke_line(x2, y2, x3, y3, tick, 1.1);
        }
    }

    fn render_code(&mut self, code: &str, x_left: f32, width: f32) {
        let style = Style {
            face: Face::Mono,
            size: 9.0,
            color: CODE_FG,
            ..Default::default()
        };
        let runs = vec![Run {
            text: code.to_string(),
            style,
        }];
        let lines = self.wrap_runs(&runs, width - 12.0);
        let line_h = 9.0 * 1.5 * PT_TO_MM;

        for line in &lines {
            self.ensure(line_h);
            let y_top = self.y;
            let y_bottom = y_top - line_h;
            self.fill_rect(x_left, y_bottom, x_left + width, y_top, CODE_BG);
            self.fill_rect(x_left, y_bottom, x_left + 1.2, y_top, [0.78, 0.81, 0.85]);
            self.draw_line(line, x_left + 6.0);
            self.y = y_bottom;
        }
        if lines.is_empty() {
            self.ensure(line_h);
            let y_top = self.y;
            self.fill_rect(x_left, y_top - line_h, x_left + width, y_top, CODE_BG);
            self.y -= line_h;
        }
    }

    fn render_table(
        &mut self,
        aligns: &[crate::markdown::ast::Align],
        head: &[Vec<Inline>],
        rows: &[Vec<Vec<Inline>>],
        x_left: f32,
        width: f32,
    ) {
        let cols = head
            .len()
            .max(rows.iter().map(|r| r.len()).max().unwrap_or(0));
        if cols == 0 {
            return;
        }
        let col_w = width / cols as f32;
        let pad = 2.2;

        let header_style = Style {
            face: Face::Bold,
            size: 9.8,
            color: HEADING,
            ..Default::default()
        };
        let cell_style = Style {
            face: Face::Regular,
            size: 9.8,
            color: BODY,
            ..Default::default()
        };

        if !head.is_empty() {
            let cells = self.table_cells(head, &header_style, cols, col_w, pad);
            self.table_row(aligns, cells, &header_style, true, x_left, width, col_w, pad);
        }
        for r in rows {
            let cells = self.table_cells(r, &cell_style, cols, col_w, pad);
            self.table_row(aligns, cells, &cell_style, false, x_left, width, col_w, pad);
        }
    }

    fn table_cells(
        &self,
        cells: &[Vec<Inline>],
        style: &Style,
        cols: usize,
        col_w: f32,
        pad: f32,
    ) -> Vec<Vec<Vec<Run>>> {
        (0..cols)
            .map(|i| {
                let segs = cells.get(i).map(|c| flatten(c, style)).unwrap_or_default();
                let mut runs: Vec<Run> = Vec::new();
                for s in segs {
                    if let Seg::Text(r) = s {
                        runs.extend(r);
                    }
                }
                self.wrap_runs(&runs, (col_w - 2.0 * pad).max(10.0))
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn table_row(
        &mut self,
        aligns: &[crate::markdown::ast::Align],
        cells: Vec<Vec<Vec<Run>>>,
        style: &Style,
        is_header: bool,
        x_left: f32,
        width: f32,
        col_w: f32,
        pad: f32,
    ) {
        let nlines = cells.iter().map(|c| c.len()).max().unwrap_or(1).max(1);
        let line_h = style.size * 1.4 * PT_TO_MM;
        let row_h = nlines as f32 * line_h + 2.0 * pad;
        self.ensure(row_h);
        let top = self.y;

        for (i, cell) in cells.iter().enumerate() {
            let cx = x_left + i as f32 * col_w;
            let mut yy = top - pad;
            for line in cell {
                let lw: f32 = line.iter().map(|r| self.measure(&r.text, &r.style)).sum();
                let align = aligns
                    .get(i)
                    .copied()
                    .unwrap_or(crate::markdown::ast::Align::None);
                let ox = match align {
                    crate::markdown::ast::Align::Right => (col_w - pad - lw).max(pad),
                    crate::markdown::ast::Align::Center => ((col_w - lw) / 2.0).max(pad),
                    _ => pad,
                };
                let saved = self.y;
                self.y = yy;
                self.draw_line(line, cx + ox);
                self.y = saved;
                yy -= line_h;
            }
        }

        let y_bottom = top - row_h;
        let color = if is_header {
            [0.72, 0.75, 0.79]
        } else {
            RULE
        };
        self.stroke_line(
            x_left,
            y_bottom,
            x_left + width,
            y_bottom,
            color,
            if is_header { 0.8 } else { 0.4 },
        );
        self.y = y_bottom;
    }

    fn render_segs(&mut self, segs: &[Seg], x_left: f32, width: f32, lh: f32) {
        for seg in segs {
            match seg {
                Seg::Text(runs) => {
                    if runs.is_empty() {
                        continue;
                    }
                    self.render_runs(runs, x_left, width, lh);
                }
                Seg::Image { dest, alt } => self.render_image(dest, alt, x_left, width),
            }
        }
    }

    fn render_runs(&mut self, runs: &[Run], x_left: f32, width: f32, lh: f32) {
        let lines = self.wrap_runs(runs, width);
        for line in &lines {
            if line.is_empty() {
                let size = runs.first().map(|r| r.style.size).unwrap_or(BODY_SIZE);
                self.y -= size * lh * PT_TO_MM;
                continue;
            }
            let size = line.iter().map(|r| r.style.size).fold(0.0f32, f32::max);
            let line_h = size * lh * PT_TO_MM;
            self.ensure(line_h);
            self.draw_line(line, x_left);
            self.y -= line_h;
        }
    }

    fn render_image(&mut self, dest: &str, alt: &str, x_left: f32, max_w: f32) {
        let path = resolve_path(dest, self.opts.base_dir.as_deref());
        let src = match image::open(&path) {
            Ok(i) => i,
            Err(_) => {
                self.render_missing_image(dest, alt, x_left, max_w);
                return;
            }
        };

        // Flatten transparency onto white and scale the photo down before it
        // becomes a PDF image: the placement below is computed from the pixel
        // size, so the pixels handed to printpdf must be the final ones.
        let src = if src.width() > 1400 || src.height() > 1400 {
            src.resize(1400, 1400, image::imageops::FilterType::Triangle)
        } else {
            src
        };
        let rgba = src.to_rgba8();
        let (pw, ph) = (rgba.width(), rgba.height());
        if pw < 1 || ph < 1 {
            return;
        }
        let mut rgb_bytes = Vec::with_capacity(pw as usize * ph as usize * 3);
        for p in rgba.pixels() {
            let a = p[3] as u32;
            let blend = |c: u8| ((c as u32 * a + 255 * (255 - a) + 127) / 255) as u8;
            rgb_bytes.push(blend(p[0]));
            rgb_bytes.push(blend(p[1]));
            rgb_bytes.push(blend(p[2]));
        }

        let pw_f = pw as f32;
        let ph_f = ph as f32;
        let mut w_mm = max_w.min(175.0);
        let natural = pw_f / 96.0 * 25.4;
        if natural < w_mm {
            w_mm = natural.max(12.0);
        }
        let mut h_mm = w_mm * ph_f / pw_f;
        const MAX_H: f32 = 185.0;
        if h_mm > MAX_H {
            h_mm = MAX_H;
            w_mm = h_mm * pw_f / ph_f;
        }

        self.ensure(h_mm + 6.0);
        let y_bottom = self.y - h_mm;
        let dpi = pw_f * 25.4 / w_mm;

        let raw = RawImage {
            pixels: RawImageData::U8(rgb_bytes),
            width: pw as usize,
            height: ph as usize,
            data_format: RawImageFormat::RGB8,
            tag: Vec::new(),
        };
        let id = self.doc.add_image(&raw);
        self.op(Op::UseXobject {
            id,
            transform: XObjectTransform {
                translate_x: Some(Mm(x_left).into()),
                translate_y: Some(Mm(y_bottom).into()),
                rotate: None,
                scale_x: None,
                scale_y: None,
                dpi: Some(dpi),
                no_auto_scale: false,
            },
        });

        self.y = y_bottom - 4.0;
    }

    fn render_missing_image(&mut self, dest: &str, alt: &str, x_left: f32, max_w: f32) {
        let style = Style {
            face: Face::Italic,
            size: 9.5,
            color: MUTED,
            ..Default::default()
        };
        let label = if alt.trim().is_empty() {
            dest.to_string()
        } else {
            format!("{alt} ({dest})")
        };
        let runs = vec![Run {
            text: format!("[image not found: {label}]"),
            style,
        }];
        let lines = self.wrap_runs(&runs, max_w);
        let line_h = 9.5 * 1.45 * PT_TO_MM;
        let h = lines.len() as f32 * line_h + 4.0;
        self.ensure(h);
        let top = self.y;
        self.fill_rect(x_left, top - h, x_left + max_w, top, [0.97, 0.97, 0.975]);
        self.stroke_line(x_left, top - h, x_left + max_w, top - h, RULE, 0.4);
        self.stroke_line(x_left, top, x_left + max_w, top, RULE, 0.4);
        self.y = top - 2.0;
        for line in &lines {
            self.draw_line(line, x_left + 3.0);
            self.y -= line_h;
        }
    }

    fn finish(mut self) -> Result<Vec<u8>, String> {
        self.new_page();
        let pages = std::mem::take(&mut self.pages);
        let mut doc = self.doc;
        doc.with_pages(pages);

        let save = PdfSaveOptions {
            optimize: true,
            subset_fonts: true,
            secure: true,
            image_optimization: Some(ImageOptimizationOptions {
                quality: Some(0.82),
                // The images are already scaled by `render_image`; letting
                // printpdf scale them again would break the dpi used to place
                // them, so only the compression is wanted here.
                max_image_size: Some("4gb".to_string()),
                ..Default::default()
            }),
        };
        let mut warnings = Vec::new();
        Ok(doc.save(&save, &mut warnings))
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn atoms_to_runs(atoms: Vec<Atom>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for a in atoms {
        match out.last_mut() {
            Some(r) if r.style == a.style => r.text.push_str(&a.text),
            _ => out.push(Run {
                text: a.text,
                style: a.style,
            }),
        }
    }
    out
}

/// Splits into (token, is_whitespace) pairs preserving order.
fn split_tokens(s: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < s.len() {
        let start = i;
        let first = s[i..].chars().next().unwrap();
        let is_space = first.is_whitespace();
        while i < s.len() {
            let c = s[i..].chars().next().unwrap();
            if c.is_whitespace() != is_space {
                break;
            }
            i += c.len_utf8();
        }
        out.push((&s[start..i], is_space));
    }
    out
}

fn resolve_path(dest: &str, base: Option<&Path>) -> PathBuf {
    let p = Path::new(dest);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    match base {
        Some(b) => b.join(p),
        None => p.to_path_buf(),
    }
}

fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        if in_tag {
            if c == '>' {
                in_tag = false;
                out.push('\n');
            }
        } else if c == '<' {
            in_tag = true;
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageEncoder;

    /// Renders the demo document, reads the PDF back in and rasterises every
    /// page to PNG.
    ///
    /// Reading it back catches broken output that a byte comparison would
    /// miss; the PNGs land in `target/pdf-check/` so the layout can be looked
    /// at (`page-1.png`, `page-2.png`, ...).
    #[test]
    fn demo_pdf_round_trips() {
        let src = std::fs::read_to_string("samples/demo.md").expect("read samples/demo.md");
        let doc = crate::markdown::parse(&src);
        let opts = PdfOptions {
            base_dir: Some(PathBuf::from("samples")),
            ..Default::default()
        };
        let bytes = to_pdf(&doc, &opts).expect("render the PDF");
        assert!(bytes.starts_with(b"%PDF-"), "output is not a PDF");

        let mut warnings = Vec::new();
        let parsed = printpdf::PdfDocument::parse(
            &bytes,
            &printpdf::PdfParseOptions::default(),
            &mut warnings,
        )
        .expect("the generated PDF must parse again");

        // Text of the document survives the trip.
        let text = parsed.extract_text();
        let all = text.iter().flatten().cloned().collect::<Vec<_>>().join(" ");
        for needle in [
            "LuxNotes Handbuch",
            "Textauszeichnung",
            "Aufzählungen",
            "Taskliste",
            "Tabelle",
        ] {
            assert!(all.contains(needle), "missing {needle:?} in the extracted text");
        }

        // Every page can be rendered, which exercises fonts, shapes and images.
        let out_dir = PathBuf::from("target/pdf-check");
        std::fs::create_dir_all(&out_dir).expect("create target/pdf-check");

        // The placement of the two photos: check the operators as they are
        // written. `PdfDocument::parse` does not rebuild the image transform,
        // so the round-trip cannot be used for this.
        let mut probe = Writer::new(
            PdfOptions {
                base_dir: Some(PathBuf::from("samples")),
                ..Default::default()
            },
            load_fonts().unwrap(),
        )
        .unwrap();
        probe.render_blocks(&doc.blocks, probe.opts.margin, probe.content_width());
        let mut ops: Vec<&Op> = probe.ops.iter().collect();
        for page in &probe.pages {
            ops.extend(page.ops.iter());
        }
        let placed: Vec<(f32, f32, f32)> = ops
            .iter()
            .filter_map(|o| match o {
                Op::UseXobject { transform, .. } => Some((
                    transform.translate_x.map(|p| p.0).unwrap_or(f32::NAN),
                    transform.translate_y.map(|p| p.0).unwrap_or(f32::NAN),
                    transform.dpi.unwrap_or(f32::NAN),
                )),
                _ => None,
            })
            .collect();
        assert!(
            placed.len() >= 2,
            "expected the two photos to be placed, found {}",
            placed.len()
        );
        // A4 is 595 x 842 pt; the margin is 20 mm = 56.7 pt.
        for (x, y, dpi) in &placed {
            println!("placed image: x={x:.1}pt y={y:.1}pt dpi={dpi:.0}");
            assert!(
                *x >= 50.0 && *x <= 400.0,
                "image x position outside the text column: {x} pt"
            );
            assert!(
                *y >= 50.0 && *y <= 800.0,
                "image y position outside the page: {y} pt"
            );
            assert!(*dpi > 20.0, "implausible dpi: {dpi}");
        }

        let mut rendered = 0usize;
        for (i, page) in parsed.pages.iter().enumerate() {
            let svg = page.to_svg(
                &parsed.resources,
                &printpdf::PdfToSvgOptions::default(),
                &mut warnings,
            );
            std::fs::write(out_dir.join(format!("page-{}.svg", i + 1)), &svg)
                .expect("write page svg");
            if let Some(png) = rasterise_svg(&svg) {
                std::fs::write(out_dir.join(format!("page-{}.png", i + 1)), png)
                    .expect("write page png");
                rendered += 1;
            }
        }
        assert_eq!(rendered, parsed.pages.len(), "every page must rasterise");
        assert!(parsed.pages.len() >= 2, "expected several pages");
    }

    fn rasterise_svg(svg: &str) -> Option<Vec<u8>> {
        let opt = usvg::Options::default();
        let resolvers = usvg::Resolvers::default();
        let tree = usvg::Tree::from_str(svg, &opt, &resolvers).ok()?;
        let size = tree.size().to_int_size();
        let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height())?;
        // The SVG has no page background (a PDF viewer draws white), so paint
        // it here to make the preview readable.
        pixmap.fill(tiny_skia::Color::WHITE);
        resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());

        // tiny-skia is premultiplied, image viewers expect straight alpha.
        let mut data = pixmap.take();
        for px in data.chunks_exact_mut(4) {
            let a = px[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut px[..3] {
                    *c = (((*c as u32) * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        let img = image::RgbaImage::from_raw(size.width(), size.height(), data)?;
        let mut out = Vec::new();
        image::codecs::png::PngEncoder::new(&mut out)
            .write_image(
                img.as_raw(),
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgba8,
            )
            .ok()?;
        Some(out)
    }
}
