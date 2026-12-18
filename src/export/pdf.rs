//! Markdown -> PDF via `printpdf`, with a small hand-rolled layout engine.
//!
//! The engine works from the same AST as the screen renderer. It measures text
//! with `ttf-parser`, breaks lines greedily and paginates automatically.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use printpdf::{
    path::{PaintMode, WindingOrder},
    Actions, BorderArray, Color, ColorArray, ColorBits, ColorSpace, HighlightingMode, Image,
    ImageFilter, ImageTransform, ImageXObject, IndirectFontRef, Line as PdfLine, LinkAnnotation,
    Mm, PdfDocument, PdfDocumentReference, PdfLayerIndex, PdfLayerReference, PdfPageIndex, Point,
    Polygon, Px, Rect, Rgb,
};

use crate::fonts::{load_fonts, Face};
use crate::markdown::ast::{plain, Block, Document, Inline};

const PT_TO_MM: f32 = 25.4 / 72.0;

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
                    let mut s = style.clone();
                    s.face = Face::Mono;
                    s.size = style.size * 0.92;
                    s.color = CODE_FG;
                    self.push(t, &s);
                }
                Inline::Emph(k) => {
                    let mut s = style.clone();
                    s.face = italic_face(style.face);
                    self.inlines(k, &s);
                }
                Inline::Strong(k) => {
                    let mut s = style.clone();
                    s.face = bold_face(style.face);
                    self.inlines(k, &s);
                }
                Inline::Strike(k) => {
                    let mut s = style.clone();
                    s.strike = true;
                    self.inlines(k, &s);
                }
                Inline::Link {
                    dest, children, ..
                } => {
                    let mut s = style.clone();
                    s.color = LINK;
                    s.underline = true;
                    s.link = Some(dest.clone());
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
// Metrics
// ---------------------------------------------------------------------------

struct Metrics {
    face: ttf_parser::Face<'static>,
    upem: f32,
}

impl Metrics {
    fn new(bytes: &[u8]) -> Result<Self, String> {
        let data: &'static [u8] = Box::leak(bytes.to_vec().into_boxed_slice());
        let face =
            ttf_parser::Face::parse(data, 0).map_err(|e| format!("unreadable font: {e:?}"))?;
        Ok(Self {
            upem: face.units_per_em() as f32,
            face,
        })
    }

    /// Width in points for the given nominal font size.
    fn width(&self, text: &str, size: f32) -> f32 {
        let mut units: i64 = 0;
        for c in text.chars() {
            if let Some(gid) = self.face.glyph_index(c) {
                units += self.face.glyph_hor_advance(gid).unwrap_or(0) as i64;
            }
        }
        units as f32 / self.upem * size
    }

    /// Ascender height in points.
    fn ascent(&self, size: f32) -> f32 {
        self.face.ascender() as f32 / self.upem * size
    }
}

struct FaceRes {
    font: IndirectFontRef,
    metrics: Metrics,
}

// ---------------------------------------------------------------------------
// Writer
// ---------------------------------------------------------------------------

struct Writer {
    doc: PdfDocumentReference,
    page: PdfPageIndex,
    layer: PdfLayerIndex,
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
        let (doc, page, layer) = PdfDocument::new(opts.title.clone(), Mm(opts.page_w), Mm(opts.page_h), "Content");
        let doc = doc
            .with_title(opts.title.clone())
            .with_author(opts.author.clone())
            .with_creator("LuxNotes");

        let mk = |bytes: Vec<u8>| -> Result<FaceRes, String> {
            let metrics = Metrics::new(&bytes)?;
            // subsetting keeps only the glyphs that are actually used
            let font = doc
                .add_external_font_with_subsetting(Cursor::new(bytes), true)
                .map_err(|e| format!("cannot register font: {e:?}"))?;
            Ok(FaceRes { font, metrics })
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
            page,
            layer,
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

    fn layer(&self) -> PdfLayerReference {
        self.doc.get_page(self.page).get_layer(self.layer)
    }

    fn content_width(&self) -> f32 {
        self.opts.page_w - 2.0 * self.opts.margin
    }

    fn new_page(&mut self) {
        let (p, l) = self
            .doc
            .add_page(Mm(self.opts.page_w), Mm(self.opts.page_h), "Content");
        self.page = p;
        self.layer = l;
        self.y = self.opts.page_h - self.opts.margin;
    }

    fn ensure(&mut self, h: f32) {
        if self.y - h < self.opts.margin {
            self.new_page();
        }
    }

    fn measure(&self, text: &str, style: &Style) -> f32 {
        self.face(style.face).metrics.width(text, style.size) * PT_TO_MM
    }

    // -- layout ------------------------------------------------------------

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

    /// Draws a single already-wrapped line at the current `y` (top of line box).
    fn draw_line(&mut self, runs: &[Run], x_left: f32) {
        if runs.is_empty() {
            return;
        }
        let size = runs.iter().map(|r| r.style.size).fold(0.0f32, f32::max);
        let ascent = self.face(runs[0].style.face).metrics.ascent(size) * PT_TO_MM;
        let baseline = self.y - ascent;

        let mut x = x_left;
        for r in runs {
            let fr = self.face(r.style.face);
            let w_mm = fr.metrics.width(&r.text, r.style.size) * PT_TO_MM;
            let layer = self.layer();
            layer.set_fill_color(Color::Rgb(Rgb::new(
                r.style.color[0],
                r.style.color[1],
                r.style.color[2],
                None,
            )));
            layer.use_text(r.text.as_str(), r.style.size, Mm(x), Mm(baseline), &fr.font);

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
                let layer = self.layer();
                layer.add_link_annotation(LinkAnnotation::new(
                    Rect::new(Mm(x), Mm(bottom), Mm(x + w_mm), Mm(top)),
                    Some(BorderArray::default()),
                    Some(ColorArray::default()),
                    Actions::uri(url),
                    Some(HighlightingMode::Invert),
                ));
            }
            x += w_mm;
        }
    }

    fn stroke_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: [f32; 3], thickness: f32) {
        let layer = self.layer();
        layer.set_outline_color(Color::Rgb(Rgb::new(color[0], color[1], color[2], None)));
        layer.set_outline_thickness(thickness);
        layer.add_line(PdfLine {
            points: vec![
                (Point::new(Mm(x1), Mm(y1)), false),
                (Point::new(Mm(x2), Mm(y2)), false),
            ],
            is_closed: false,
        });
    }

    fn fill_rect(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: [f32; 3]) {
        let layer = self.layer();
        layer.set_fill_color(Color::Rgb(Rgb::new(color[0], color[1], color[2], None)));
        layer.add_rect(Rect::new(Mm(x1), Mm(y1), Mm(x2), Mm(y2)).with_mode(PaintMode::Fill));
    }

    // -- blocks ------------------------------------------------------------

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
                // left accent bar
                let y_bottom = self.y.max(self.opts.margin + 1.0);
                if top_before > y_bottom {
                    self.stroke_line(x_left + 1.6, y_bottom + 1.0, x_left + 1.6, top_before - 1.0, RULE, 1.6);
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
                        "•".to_string()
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
                let runs = vec![
                    Run {
                        text: format!("[{label}] "),
                        style: Style {
                            face: Face::BoldItalic,
                            ..style.clone()
                        },
                    },
                ];
                self.render_runs(&runs, x_left + 4.0, width - 4.0, 1.45);
                self.render_blocks(blocks, x_left + 4.0, width - 4.0);
                self.y -= 1.6;
            }
        }
    }

    fn render_item(&mut self, item: &crate::markdown::ast::ListItem, marker: &str, x_left: f32, width: f32) {
        let style = Style {
            face: Face::Regular,
            size: BODY_SIZE,
            color: BODY,
            ..Default::default()
        };
        let line_h = BODY_SIZE * 1.55 * PT_TO_MM;
        let ascent = self.face(Face::Regular).metrics.ascent(BODY_SIZE) * PT_TO_MM;

        let is_bullet = marker == "•";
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
            let layer = self.layer();
            layer.set_fill_color(Color::Rgb(Rgb::new(MUTED[0], MUTED[1], MUTED[2], None)));
            layer.use_text(
                marker,
                BODY_SIZE,
                Mm(x_left),
                Mm(baseline),
                &self.face(Face::Bold).font,
            );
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
        let points: Vec<(Point, bool)> = (0..N)
            .map(|i| {
                let a = i as f32 / N as f32 * std::f32::consts::TAU;
                (
                    Point::new(Mm(cx + r * a.cos()), Mm(cy + r * a.sin())),
                    false,
                )
            })
            .collect();
        let layer = self.layer();
        layer.set_fill_color(Color::Rgb(Rgb::new(color[0], color[1], color[2], None)));
        layer.add_polygon(Polygon {
            rings: vec![points],
            mode: PaintMode::Fill,
            winding_order: WindingOrder::NonZero,
        });
    }

    /// Draws a task-list checkbox, optionally ticked.
    fn draw_checkbox(&mut self, x: f32, y_bottom: f32, size: f32, checked: bool) {
        let layer = self.layer();
        layer.set_outline_color(Color::Rgb(Rgb::new(0.45, 0.48, 0.53, None)));
        layer.set_outline_thickness(0.6);
        layer.add_rect(
            Rect::new(Mm(x), Mm(y_bottom), Mm(x + size), Mm(y_bottom + size))
                .with_mode(PaintMode::Stroke),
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
            // background band + accent bar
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
                // flatten() may yield image segments; keep only text runs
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

        // 200 dpi is plenty for on-screen and print reading; it also keeps the
        // exported PDF small even when the source photo is huge.
        const MAX_PX: u32 = 1400;
        let img = if src.width() > MAX_PX || src.height() > MAX_PX {
            src.resize(MAX_PX, MAX_PX, image::imageops::FilterType::Lanczos3)
        } else {
            src
        };

        // Flatten transparency onto white, then JPEG-encode.
        let rgba = img.to_rgba8();
        let (pw, ph) = (rgba.width(), rgba.height());
        if pw < 1 || ph < 1 {
            return;
        }
        let mut flat = image::RgbImage::new(pw, ph);
        for (x, y, p) in rgba.enumerate_pixels() {
            let a = p[3] as u32;
            let blend = |c: u8| ((c as u32 * a + 255 * (255 - a) + 127) / 255) as u8;
            flat.put_pixel(x, y, image::Rgb([blend(p[0]), blend(p[1]), blend(p[2])]));
        }

        let mut encoded: Vec<u8> = Vec::new();
        let jpeg_ok = image::DynamicImage::ImageRgb8(flat)
            .write_to(&mut std::io::Cursor::new(&mut encoded), image::ImageFormat::Jpeg)
            .is_ok();
        let (image_data, filter) = if jpeg_ok {
            (encoded, Some(ImageFilter::DCT))
        } else {
            (rgba_to_raw(&rgba), None)
        };

        let pw = pw as f32;
        let ph = ph as f32;
        let mut w_mm = max_w.min(175.0);
        let natural = pw / 96.0 * 25.4;
        if natural < w_mm {
            w_mm = natural.max(12.0);
        }
        let mut h_mm = w_mm * ph / pw;
        const MAX_H: f32 = 185.0;
        if h_mm > MAX_H {
            h_mm = MAX_H;
            w_mm = h_mm * pw / ph;
        }

        self.ensure(h_mm + 6.0);
        let y_bottom = self.y - h_mm;
        let dpi = pw * 25.4 / w_mm;

        let xobj = ImageXObject {
            width: Px(rgba.width() as usize),
            height: Px(rgba.height() as usize),
            color_space: ColorSpace::Rgb,
            bits_per_component: ColorBits::Bit8,
            interpolate: true,
            image_data,
            image_filter: filter,
            smask: None,
            clipping_bbox: None,
        };
        let image = Image::from(xobj);
        image.add_to_layer(
            self.layer(),
            ImageTransform {
                translate_x: Some(Mm(x_left)),
                translate_y: Some(Mm(y_bottom)),
                rotate: None,
                scale_x: None,
                scale_y: None,
                dpi: Some(dpi),
            },
        );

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

    fn finish(self) -> Result<Vec<u8>, String> {
        self.doc
            .save_to_bytes()
            .map_err(|e| format!("cannot write PDF: {e:?}"))
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Flattens an RGBA buffer to packed RGB (used only when JPEG encoding fails).
fn rgba_to_raw(rgba: &image::RgbaImage) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.width() as usize * rgba.height() as usize * 3);
    for p in rgba.pixels() {
        out.push(p[0]);
        out.push(p[1]);
        out.push(p[2]);
    }
    out
}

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
    if dest.starts_with("data:") {
        return PathBuf::from(dest);
    }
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
