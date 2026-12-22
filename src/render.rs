//! Renders the Markdown AST as egui widgets.
//!
//! Everything is drawn from the same [`Document`] the exporters use, so the
//! screen and the exported files always agree. Fonts are registered as
//! explicit families (body / bold / italic / bold-italic / mono), which keeps
//! the rendering independent of egui's own bold handling.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::text::LayoutJob;
use egui::{
    Color32, CornerRadius, FontFamily, FontId, Margin, Rect, RichText, Stroke, TextFormat, Ui,
    Vec2,
};

use crate::markdown::ast::{plain, Align, Block, Document, Inline, ListItem};

// ---------------------------------------------------------------------------
// Theme
// ---------------------------------------------------------------------------

/// Colours shared by the screen renderer and the egui chrome.
///
/// Values come straight from the Luxbox design system used by the sibling
/// projects (see `LuxPic/src/styles.css` and the `Luxbox`/`LuxPic` icons):
/// a purple accent, a near-black neutral ramp and a warm orange highlight.
#[derive(Clone, Copy)]
pub struct Theme {
    pub text: Color32,
    pub heading: Color32,
    pub muted: Color32,
    pub link: Color32,
    pub code_fg: Color32,
    pub code_bg: Color32,
    pub quote_bg: Color32,
    pub quote_bar: Color32,
    pub border: Color32,
    pub rule: Color32,
    pub table_stripe: Color32,
    pub accent: Color32,
    /// The orange from the Luxbox icon set, used for highlights and ticks.
    pub accent_warm: Color32,
    /// Background behind the whole window (`--bg`).
    pub bg: Color32,
    /// Panel/toolbar background (`--panel`).
    pub panel: Color32,
    /// Raised or inset surfaces (`--panel-2`).
    pub panel_2: Color32,
    /// The working area behind the document (`--canvas-bg`), carries the
    /// dotted grid.
    pub canvas: Color32,
    /// The document page floating on the canvas.
    pub page: Color32,
    /// Dots of the canvas grid (`rgba(255,255,255,0.03)`).
    pub dot: Color32,
    /// `--accent-soft`: background of a selected toolbar button.
    pub accent_soft: Color32,
    /// `rgba(139,92,246,0.6)`: outline of a selected toolbar button.
    pub accent_border: Color32,
}

impl Theme {
    /// `--bg: #131418` · `--panel: #1b1d23` · `--accent: #722ec5`
    pub fn dark() -> Self {
        Self {
            text: Color32::from_rgb(233, 235, 239),       // #e9ebef
            heading: Color32::from_rgb(244, 245, 248),    // #f4f5f8
            muted: Color32::from_rgb(154, 161, 171),      // #9aa1ab
            link: Color32::from_rgb(154, 99, 232),        // #9a63e8
            code_fg: Color32::from_rgb(226, 229, 236),
            code_bg: Color32::from_rgb(14, 15, 19),       // #0e0f13
            quote_bg: Color32::from_rgb(27, 29, 35),      // #1b1d23
            quote_bar: Color32::from_rgb(114, 46, 197),   // #722ec5
            border: Color32::from_rgb(46, 49, 58),        // #2e313a
            rule: Color32::from_rgb(46, 49, 58),
            table_stripe: Color32::from_rgb(27, 29, 35),
            accent: Color32::from_rgb(114, 46, 197),      // #722ec5
            accent_warm: Color32::from_rgb(242, 165, 65), // #f2a541
            bg: Color32::from_rgb(19, 20, 24),            // #131418
            panel: Color32::from_rgb(27, 29, 35),         // #1b1d23
            panel_2: Color32::from_rgb(36, 38, 45),       // #24262d
            canvas: Color32::from_rgb(14, 15, 19),        // #0e0f13
            page: Color32::from_rgb(30, 32, 39),          // #1e2027
            dot: Color32::from_rgba_unmultiplied(255, 255, 255, 8),
            accent_soft: Color32::from_rgba_unmultiplied(114, 46, 197, 46),
            accent_border: Color32::from_rgba_unmultiplied(139, 92, 246, 153),
        }
    }

    /// Light counterpart of [`Self::dark`], same purple accent.
    pub fn light() -> Self {
        Self {
            text: Color32::from_rgb(36, 26, 51),          // #241a33
            heading: Color32::from_rgb(26, 18, 38),
            muted: Color32::from_rgb(107, 101, 119),      // #6b6577
            link: Color32::from_rgb(114, 46, 197),        // #722ec5
            code_fg: Color32::from_rgb(58, 43, 82),
            code_bg: Color32::from_rgb(242, 239, 248),    // #f2eff8
            quote_bg: Color32::from_rgb(247, 245, 252),
            quote_bar: Color32::from_rgb(114, 46, 197),
            border: Color32::from_rgb(217, 212, 228),     // #d9d4e4
            rule: Color32::from_rgb(227, 222, 238),
            table_stripe: Color32::from_rgb(247, 245, 252),
            accent: Color32::from_rgb(114, 46, 197),
            accent_warm: Color32::from_rgb(224, 143, 32),
            bg: Color32::from_rgb(246, 245, 249),
            panel: Color32::from_rgb(255, 255, 255),
            panel_2: Color32::from_rgb(238, 235, 244),
            canvas: Color32::from_rgb(231, 228, 238),
            page: Color32::from_rgb(255, 255, 255),
            dot: Color32::from_rgba_unmultiplied(0, 0, 0, 13),
            accent_soft: Color32::from_rgba_unmultiplied(114, 46, 197, 30),
            accent_border: Color32::from_rgba_unmultiplied(139, 92, 246, 140),
        }
    }

    /// Applies the palette to egui's chrome (menus, buttons, sliders, text).
    ///
    /// Note that `Visuals::strong_text_color()` is `widgets.active.fg_stroke`,
    /// so the "active" foreground has to stay readable on the plain background
    /// as well as on the accent colour — otherwise bold labels turn invisible.
    pub fn apply_to_visuals(&self, dark: bool, v: &mut egui::Visuals) {
        // Colour of text that sits on top of `active.bg_fill`.
        // Colour used for `RichText::strong()` and hovered text.
        let strong = if dark {
            Color32::from_rgb(244, 245, 248)
        } else {
            Color32::from_rgb(26, 18, 38)
        };
        let active_bg = self.accent_soft;
        let hover_bg = if dark {
            Color32::from_rgb(46, 49, 58)
        } else {
            Color32::from_rgb(235, 228, 250)
        };

        v.dark_mode = dark;
        v.override_text_color = Some(self.text);
        v.window_fill = self.bg;
        v.panel_fill = self.panel;
        v.faint_bg_color = self.panel_2;
        v.extreme_bg_color = self.code_bg;
        v.code_bg_color = self.code_bg;
        v.window_stroke = egui::Stroke::new(1.0f32, self.border);
        // Blurred shadows are a full-area alpha fill per frame — keep them off
        // for the always-drawn chrome and use them only for modal dialogs.
        v.window_shadow = egui::Shadow::NONE;
        v.popup_shadow = egui::Shadow::NONE;
        v.hyperlink_color = self.link;
        v.error_fg_color = Color32::from_rgb(255, 82, 82); // #ff5252
        v.warn_fg_color = self.accent_warm;
        v.selection.bg_fill = self.accent_soft;
        v.selection.stroke = egui::Stroke::new(1.0f32, self.accent_border);
        v.slider_trailing_fill = true;

        // `.tbtn` component spec from LuxPic: 7px radius, transparent at rest,
        // `--panel-2` on hover, `--accent-soft` + accent outline when selected.
        let r = egui::CornerRadius::same(7);
        let w = &mut v.widgets;
        for widget in [
            &mut w.noninteractive,
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.open,
        ] {
            widget.corner_radius = r;
        }

        // `noninteractive.weak_bg_fill` is what disabled/weak text fades
        // towards, so it must not be the background itself.
        w.noninteractive.bg_fill = self.panel;
        w.noninteractive.weak_bg_fill = self.panel_2;
        w.noninteractive.bg_stroke = egui::Stroke::new(1.0f32, self.border);
        w.noninteractive.fg_stroke = egui::Stroke::new(1.0f32, self.text);

        // At rest a button has no background at all.
        w.inactive.bg_fill = self.panel_2;
        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        w.inactive.bg_stroke = egui::Stroke::NONE;
        w.inactive.fg_stroke = egui::Stroke::new(1.0f32, self.text);

        w.hovered.bg_fill = hover_bg;
        w.hovered.weak_bg_fill = hover_bg;
        w.hovered.bg_stroke = egui::Stroke::NONE;
        w.hovered.fg_stroke = egui::Stroke::new(1.0f32, strong);

        w.active.bg_fill = active_bg;
        w.active.weak_bg_fill = active_bg;
        w.active.bg_stroke = egui::Stroke::new(1.0f32, self.accent_border);
        w.active.fg_stroke = egui::Stroke::new(1.0f32, self.link);

        w.open.bg_fill = active_bg;
        w.open.weak_bg_fill = active_bg;
        w.open.bg_stroke = egui::Stroke::new(1.0f32, self.accent_border);
        w.open.fg_stroke = egui::Stroke::new(1.0f32, self.link);
    }
}

// ---------------------------------------------------------------------------
// Text style
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct Style {
    pub size: f32,
    pub color: Color32,
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub chip: bool,
    pub underline: bool,
    pub strikethrough: bool,
}

impl Style {
    pub fn body(theme: &Theme) -> Self {
        Self {
            size: 15.0,
            color: theme.text,
            bold: false,
            italic: false,
            mono: false,
            chip: false,
            underline: false,
            strikethrough: false,
        }
    }

    fn family(&self) -> FontFamily {
        match (self.mono, self.bold, self.italic) {
            (false, false, false) => FontFamily::Name("body".into()),
            (false, true, false) => FontFamily::Name("body-bold".into()),
            (false, false, true) => FontFamily::Name("body-italic".into()),
            (false, true, true) => FontFamily::Name("body-bolditalic".into()),
            (true, false, _) => FontFamily::Name("mono".into()),
            (true, true, _) => FontFamily::Name("mono-bold".into()),
        }
    }
}

// ---------------------------------------------------------------------------
// Per-document render state
// ---------------------------------------------------------------------------

pub struct ImageCache {
    map: HashMap<String, Option<(egui::TextureHandle, Vec2)>>,
}

impl ImageCache {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }
}

pub struct Ctx<'a> {
    pub theme: &'a Theme,
    pub base_dir: Option<PathBuf>,
    pub images: &'a mut ImageCache,
    /// Set when the user clicked a link; the app opens it.
    pub open_url: &'a mut Option<String>,
    /// Slug of the heading to scroll to (from the table of contents).
    pub scroll_to: &'a mut Option<String>,
    /// Set to the source offset of a task list item when its checkbox is
    /// clicked; the app then writes the new state back into the file.
    pub toggle: &'a mut Option<usize>,
    /// Multiplier for every font size (reading settings).
    pub text_scale: f32,
    /// Line height as a multiple of the font size (reading settings).
    pub line_spacing: f32,
    /// Whether inline images are rendered at all.
    pub show_images: bool,
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

pub fn show_document(ui: &mut Ui, c: &mut Ctx, doc: &Document) {
    show_blocks(ui, c, &doc.blocks);
}

pub fn show_blocks(ui: &mut Ui, c: &mut Ctx, blocks: &[Block]) {
    for b in blocks {
        show_block(ui, c, b);
    }
}

// ---------------------------------------------------------------------------
// Blocks
// ---------------------------------------------------------------------------

fn show_block(ui: &mut Ui, c: &mut Ctx, b: &Block) {
    match b {
        Block::Heading { level, inlines } => {
            let size = match level {
                1 => 30.0,
                2 => 23.0,
                3 => 18.5,
                4 => 16.5,
                5 => 15.5,
                _ => 14.5,
            };
            ui.add_space(if *level <= 2 { 18.0 } else { 12.0 });

            let style = Style {
                size,
                color: c.theme.heading,
                bold: true,
                ..Style::body(c.theme)
            };
            let slug = crate::markdown::ast::slug(&plain(inlines));
            let response = show_rich(ui, c, inlines, style);
            if c.scroll_to.as_deref() == Some(slug.as_str()) {
                response.scroll_to_me(Some(egui::Align::Center));
                *c.scroll_to = None;
            }

            if *level <= 2 {
                let rect = ui.available_rect_before_wrap();
                let y = ui.cursor().top() + 4.0;
                let (x1, x2) = (rect.left(), rect.right());
                ui.painter().line_segment(
                    [egui::pos2(x1, y), egui::pos2(x2, y)],
                    Stroke::new(1.0f32, c.theme.rule),
                );
                ui.add_space(10.0);
            } else {
                ui.add_space(4.0);
            }
        }

        Block::Paragraph(inlines) => {
            ui.add_space(4.0);
            show_paragraph(ui, c, inlines, Style::body(c.theme));
            ui.add_space(4.0);
        }

        Block::CodeBlock { code, .. } => {
            ui.add_space(6.0);
            let style = Style {
                size: 13.0,
                color: c.theme.code_fg,
                mono: true,
                ..Style::body(c.theme)
            };
            egui::Frame::NONE
                .fill(c.theme.code_bg)
                .stroke(Stroke::new(1.0f32, c.theme.border))
                .corner_radius(CornerRadius::same(7))
                .inner_margin(Margin::symmetric(14, 11))
                .show(ui, |ui| {
                    let w = ui.available_width();
                    ui.set_min_width(w);
                    let job = mono_job(
                        c,
                        code.trim_end_matches('\n'),
                        style,
                        w,
                    );
                    ui.add(egui::Label::new(job).wrap());
                });
            ui.add_space(8.0);
        }

        Block::Quote(inner) => {
            ui.add_space(6.0);
            let resp = egui::Frame::NONE
                .fill(c.theme.quote_bg)
                .corner_radius(CornerRadius::same(5))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    let w = ui.available_width();
                    ui.set_min_width(w);
                    show_blocks(ui, c, inner);
                });
            let rect = resp.response.rect;
            let bar = Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.top() + 6.0),
                egui::pos2(rect.left() + 4.5, rect.bottom() - 6.0),
            );
            ui.painter()
                .rect_filled(bar, CornerRadius::same(2), c.theme.quote_bar);
            ui.add_space(8.0);
        }

        Block::List {
            ordered,
            start,
            items,
        } => {
            ui.add_space(4.0);
            let mut n = *start;
            for item in items {
                let marker = if *ordered {
                    let m = format!("{n}.");
                    n += 1;
                    m
                } else {
                    String::new()
                };
                show_item(ui, c, item, &marker, 0.0);
            }
            ui.add_space(4.0);
        }

        Block::Rule => {
            ui.add_space(10.0);
            let rect = ui.available_rect_before_wrap();
            let y = ui.cursor().top();
            ui.painter().line_segment(
                [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                Stroke::new(1.0f32, c.theme.rule),
            );
            ui.add_space(10.0);
        }

        Block::Table { aligns, head, rows } => {
            ui.add_space(6.0);
            let cols = head
                .len()
                .max(rows.iter().map(|r| r.len()).max().unwrap_or(0));
            if cols > 0 {
                let total_w = ui.available_width();
                let spacing = 12.0f32;
                let col_w =
                    ((total_w - (cols as f32 - 1.0) * spacing) / cols as f32).max(48.0);

                if !head.is_empty() {
                    let style = Style {
                        size: 14.0,
                        color: c.theme.heading,
                        bold: true,
                        ..Style::body(c.theme)
                    };
                    let rect = table_row(ui, c, head, aligns, cols, col_w, spacing, style, None);
                    table_line(ui, rect.bottom(), c.theme.border, 1.2);
                }
                for (n, row) in rows.iter().enumerate() {
                    let style = Style {
                        size: 14.0,
                        ..Style::body(c.theme)
                    };
                    let bg = if n % 2 == 1 {
                        Some(c.theme.table_stripe)
                    } else {
                        None
                    };
                    let rect = table_row(ui, c, row, aligns, cols, col_w, spacing, style, bg);
                    table_line(ui, rect.bottom(), c.theme.rule, 1.0);
                }
            }
            ui.add_space(8.0);
        }

        Block::Html(html) => {
            let text = strip_tags(html);
            if !text.trim().is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(text.trim()).color(c.theme.muted).size(14.0),
                );
                ui.add_space(4.0);
            }
        }

        Block::FootnoteDef { label, blocks } => {
            ui.add_space(4.0);
            egui::Frame::NONE
                .fill(c.theme.code_bg)
                .corner_radius(CornerRadius::same(5))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    let w = ui.available_width();
                    ui.set_min_width(w);
                    ui.label(
                        RichText::new(format!("[{label}]"))
                            .color(c.theme.muted)
                            .italics()
                            .size(13.0),
                    );
                    show_blocks(ui, c, blocks);
                });
            ui.add_space(6.0);
        }
    }
}

/// Draws one table row with fixed column widths and returns its rect.
///
/// Column widths are computed once by the caller: asking the grid/`Ui` for the
/// available width inside a cell would feed the cell's own (initially tiny)
/// width back into the text wrap, which collapses the column.
#[allow(clippy::too_many_arguments)]
fn table_row(
    ui: &mut Ui,
    c: &mut Ctx,
    cells: &[Vec<Inline>],
    aligns: &[Align],
    cols: usize,
    col_w: f32,
    spacing: f32,
    style: Style,
    bg: Option<Color32>,
) -> Rect {
    let pad_x = 6.0f32;
    let inner_w = (col_w - 2.0 * pad_x).max(10.0);

    let resp = egui::Frame::NONE
        .fill(bg.unwrap_or(Color32::TRANSPARENT))
        .inner_margin(Margin::symmetric(0, 4))
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                for i in 0..cols {
                    let cell = cells.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
                    let (job, links) = build_job(c, cell, style, inner_w);
                    let galley = ui.fonts(|f| f.layout_job(job));
                    let size = galley.size();
                    let (response, painter) =
                        ui.allocate_painter(egui::vec2(col_w, size.y), egui::Sense::click());
                    let dx = match aligns.get(i).copied().unwrap_or(Align::None) {
                        Align::Right => (inner_w - size.x).max(0.0),
                        Align::Center => ((inner_w - size.x) / 2.0).max(0.0),
                        _ => 0.0,
                    };
                    painter.galley(
                        response.rect.min + egui::vec2(pad_x + dx, 0.0),
                        galley.clone(),
                        style.color,
                    );
                    handle_links(ui, c, &links, &galley, &response);
                }
            });
        });
    resp.response.rect
}

fn table_line(ui: &mut Ui, y: f32, color: Color32, thickness: f32) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        Stroke::new(thickness, color),
    );
    ui.add_space(2.0);
}

fn handle_links(
    ui: &mut Ui,
    c: &mut Ctx,
    links: &[LinkRange],
    galley: &egui::Galley,
    response: &egui::Response,
) {
    if links.is_empty() {
        return;
    }
    if let Some(pos) = response.hover_pos() {
        if link_at(galley, pos - response.rect.min, links).is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            if let Some(url) = link_at(galley, pos - response.rect.min, links) {
                *c.open_url = Some(url);
            }
        }
    }
}

fn show_item(ui: &mut Ui, c: &mut Ctx, item: &ListItem, marker: &str, indent: f32) {
    let bullet = marker.is_empty();
    let marker_w = if bullet { 18.0 } else { 24.0 };

    ui.horizontal_top(|ui| {
        ui.add_space(indent);

        // marker column — a task-list checkbox takes its place
        let show_marker = item.checked.is_none();
        let marker_style = Style {
            size: 15.0,
            color: c.theme.muted,
            bold: !bullet,
            ..Style::body(c.theme)
        };
        if show_marker {
            let mjob = if bullet {
                let mut job = LayoutJob::default();
                job.wrap.max_width = marker_w;
                job.append(
                    "•",
                    0.0,
                    TextFormat {
                        font_id: FontId::new(17.0, FontFamily::Name("body".into())),
                        color: c.theme.muted,
                        ..Default::default()
                    },
                );
                job
            } else {
                let mut job = LayoutJob::default();
                job.wrap.max_width = marker_w;
                job.append(marker, 0.0, text_format(c, marker_style));
                job
            };
            ui.allocate_ui_with_layout(
                Vec2::new(marker_w, 18.0),
                egui::Layout::left_to_right(egui::Align::TOP),
                |ui| {
                    ui.add(egui::Label::new(mjob));
                },
            );
        }

        if let Some(checked) = item.checked {
            let (rect, resp) = ui.allocate_exact_size(
                Vec2::splat(15.0),
                if item.start > 0 {
                    egui::Sense::click()
                } else {
                    egui::Sense::hover()
                },
            );
            if resp.clicked() {
                *c.toggle = Some(item.start);
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            ui.add_space(4.0);
            let painter = ui.painter();
            painter.rect_stroke(
                rect.shrink(0.5),
                CornerRadius::same(3),
                Stroke::new(1.3f32, c.theme.muted),
                egui::StrokeKind::Inside,
            );
            if checked {
                painter.rect_filled(rect.shrink(1.0), CornerRadius::same(3), c.theme.accent_warm);
                let tick = Stroke::new(1.8f32, Color32::from_rgb(36, 26, 51));
                painter.line_segment(
                    [
                        egui::pos2(rect.left() + 3.5, rect.center().y + 0.5),
                        egui::pos2(rect.center().x - 0.5, rect.bottom() - 3.5),
                    ],
                    tick,
                );
                painter.line_segment(
                    [
                        egui::pos2(rect.center().x - 0.5, rect.bottom() - 3.5),
                        egui::pos2(rect.right() - 3.0, rect.top() + 3.0),
                    ],
                    tick,
                );
            }
        }

        // content column
        ui.vertical(|ui| {
            show_blocks(ui, c, &item.blocks);
        });
    });
}

// ---------------------------------------------------------------------------
// Paragraphs (split around inline images)
// ---------------------------------------------------------------------------

fn show_paragraph(ui: &mut Ui, c: &mut Ctx, inlines: &[Inline], style: Style) {
    let mut buf: Vec<Inline> = Vec::new();
    for i in inlines {
        match i {
            Inline::Image { dest, alt, .. } => {
                if !buf.is_empty() {
                    show_rich(ui, c, &buf, style);
                    buf.clear();
                }
                show_image(ui, c, dest, &plain(alt));
            }
            other => buf.push(other.clone()),
        }
    }
    if !buf.is_empty() {
        show_rich(ui, c, &buf, style);
    }
}

/// Lays out inline content as one wrapping galley and wires up link clicks.
fn show_rich(ui: &mut Ui, c: &mut Ctx, inlines: &[Inline], style: Style) -> egui::Response {
    let (job, links) = build_job(c, inlines, style, ui.available_width());
    let galley = ui.fonts(|f| f.layout_job(job));
    let size = galley.size();
    let (response, painter) = ui.allocate_painter(size, egui::Sense::click());
    painter.galley(response.rect.min, galley.clone(), style.color);
    handle_links(ui, c, &links, &galley, &response);
    response
}

/// Character range of a link inside the laid-out text.
struct LinkRange {
    start: usize,
    end: usize,
    url: String,
}

/// Hit-tests a point inside a galley against the recorded link ranges.
///
/// The character index is derived by walking `Row::glyphs`, so this does not
/// depend on how egui numbers its cursors.
fn link_at(galley: &egui::Galley, pos: Vec2, links: &[LinkRange]) -> Option<String> {
    if links.is_empty() || galley.rows.is_empty() {
        return None;
    }

    // Pick the row the point falls into; above the first row counts as the
    // first row, below the last one as the last.
    let mut row_index = None;
    for (i, row) in galley.rows.iter().enumerate() {
        if pos.y <= row.rect.bottom() {
            row_index = Some(i);
            break;
        }
    }
    let row_index = row_index.unwrap_or(galley.rows.len() - 1);

    let mut char_index = 0usize;
    for row in galley.rows.iter().take(row_index) {
        char_index += row.glyphs.len();
    }

    let row = &galley.rows[row_index];
    let mut col = 0usize;
    for g in &row.glyphs {
        if pos.x < g.pos.x {
            break;
        }
        col += 1;
    }
    if col > 0 {
        col -= 1;
    }

    let idx = char_index + col;
    links
        .iter()
        .find(|l| idx >= l.start && idx < l.end)
        .map(|l| l.url.clone())
}

fn build_job(
    c: &Ctx,
    inlines: &[Inline],
    style: Style,
    wrap_width: f32,
) -> (LayoutJob, Vec<LinkRange>) {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    job.wrap.break_anywhere = false;
    let mut links = Vec::new();
    append_inlines(c, &mut job, inlines, style, &mut links);
    (job, links)
}

fn mono_job(c: &Ctx, text: &str, style: Style, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    job.wrap.break_anywhere = true;
    job.append(text, 0.0, text_format(c, style));
    job
}

fn text_format(c: &Ctx, s: Style) -> TextFormat {
    let size = s.size * c.text_scale;
    TextFormat {
        font_id: FontId::new(size, s.family()),
        color: s.color,
        background: if s.chip {
            c.theme.code_bg
        } else {
            Color32::TRANSPARENT
        },
        italics: false,
        underline: if s.underline {
            Stroke::new(1.0f32, s.color)
        } else {
            Stroke::NONE
        },
        strikethrough: if s.strikethrough {
            Stroke::new(1.0f32, s.color)
        } else {
            Stroke::NONE
        },
        line_height: Some(size * c.line_spacing),
        valign: egui::Align::BOTTOM,
        ..Default::default()
    }
}

fn append_inlines(
    c: &Ctx,
    job: &mut LayoutJob,
    inlines: &[Inline],
    s: Style,
    links: &mut Vec<LinkRange>,
) {
    for i in inlines {
        match i {
            Inline::Text(t) => job.append(t, 0.0, text_format(c, s)),

            Inline::Code(t) => {
                let s2 = Style {
                    mono: true,
                    chip: true,
                    size: s.size * 0.9,
                    color: c.theme.code_fg,
                    ..s
                };
                job.append(t, 0.0, text_format(c, s2));
            }

            Inline::Emph(k) => {
                append_inlines(c, job, k, Style { italic: true, ..s }, links);
            }
            Inline::Strong(k) => {
                append_inlines(c, job, k, Style { bold: true, ..s }, links);
            }
            Inline::Strike(k) => {
                append_inlines(
                    c,
                    job,
                    k,
                    Style {
                        strikethrough: true,
                        ..s
                    },
                    links,
                );
            }

            Inline::Link {
                dest, children, ..
            } => {
                let start = job.text.chars().count();
                let s2 = Style {
                    color: c.theme.link,
                    underline: true,
                    ..s
                };
                append_inlines(c, job, children, s2, links);
                let end = job.text.chars().count();
                if end > start {
                    links.push(LinkRange {
                        start,
                        end,
                        url: dest.clone(),
                    });
                }
            }

            Inline::Image { alt, dest, .. } => {
                let label = {
                    let a = plain(alt);
                    if a.trim().is_empty() {
                        dest.clone()
                    } else {
                        a
                    }
                };
                job.append(
                    &format!("[{label}]"),
                    0.0,
                    text_format(
                        c,
                        Style {
                            color: c.theme.muted,
                            italic: true,
                            ..s
                        },
                    ),
                );
            }

            Inline::SoftBreak => job.append(" ", 0.0, text_format(c, s)),
            Inline::HardBreak => job.append("\n", 0.0, text_format(c, s)),
            Inline::Html(h) => job.append(&strip_tags(h), 0.0, text_format(c, s)),
            Inline::FootnoteRef(l) => job.append(
                &format!("[{l}]"),
                0.0,
                text_format(
                    c,
                    Style {
                        size: s.size * 0.8,
                        color: c.theme.accent,
                        ..s
                    },
                ),
            ),
        }
    }
}

// ---------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------

const MAX_IMAGE_WIDTH: f32 = 760.0;

fn show_image(ui: &mut Ui, c: &mut Ctx, dest: &str, alt: &str) {
    ui.add_space(6.0);

    if !c.show_images {
        let label = {
            let a = alt.trim();
            if a.is_empty() {
                dest.to_string()
            } else {
                format!("{a}  ({dest})")
            }
        };
        ui.add(
            egui::Label::new(
                RichText::new(format!("[{label}]"))
                    .italics()
                    .size(12.5)
                    .color(c.theme.muted),
            )
            .wrap(),
        );
        ui.add_space(6.0);
        return;
    }

    let key = resolve_key(dest, c.base_dir.as_deref());
    if !c.images.map.contains_key(&key) {
        let loaded = load_texture(ui.ctx(), &key);
        c.images.map.insert(key.clone(), loaded);
    }

    match c.images.map.get(&key).and_then(|o| o.as_ref()) {
        Some((texture, natural)) => {
            let avail = ui.available_width().min(MAX_IMAGE_WIDTH);
            let scale = (avail / natural.x).clamp(0.0, 1.0);
            let size = *natural * scale;
            let resp = ui.add(egui::Image::new((texture.id(), size)));
            let tip = if alt.trim().is_empty() {
                dest.to_string()
            } else {
                format!("{alt}\n{dest}")
            };
            resp.on_hover_text(tip);
        }
        None => {
            let msg = crate::i18n::tf(crate::i18n::K::ImgMissing, &[("path", dest)]);
            ui.add(
                egui::Label::new(egui::RichText::new(msg).italics().color(c.theme.muted))
                    .wrap(),
            );
        }
    }
    ui.add_space(8.0);
}

fn resolve_key(dest: &str, base: Option<&Path>) -> String {
    if dest.starts_with("http://") || dest.starts_with("https://") || dest.starts_with("data:") {
        return dest.to_string();
    }
    let p = Path::new(dest);
    let full = if p.is_absolute() {
        p.to_path_buf()
    } else {
        match base {
            Some(b) => b.join(p),
            None => p.to_path_buf(),
        }
    };
    full.to_string_lossy().to_string()
}

fn load_texture(
    ctx: &egui::Context,
    key: &str,
) -> Option<(egui::TextureHandle, Vec2)> {
    if key.starts_with("http://") || key.starts_with("https://") {
        // Remote images are not fetched in this build.
        return None;
    }
    let bytes = if key.starts_with("data:") {
        decode_data_uri(key)?
    } else {
        std::fs::read(key).ok()?
    };
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();

    // Never keep the original resolution: a photo of 3840x2160 would occupy
    // ~33 MB of texture memory and cost a lot of sampling time when it is
    // drawn scaled down. 1400 px is still beyond what the page can show.
    const MAX_PX: u32 = 1400;
    let img = if img.width() > MAX_PX || img.height() > MAX_PX {
        image::imageops::resize(&img, MAX_PX, MAX_PX, image::imageops::FilterType::Triangle)
    } else {
        img
    };

    let (w, h) = (img.width() as usize, img.height() as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let color = egui::ColorImage::from_rgba_unmultiplied([w, h], &img.into_raw());
    let natural = Vec2::new(w as f32, h as f32);
    let handle = ctx.load_texture(key, color, egui::TextureOptions::LINEAR);
    Some((handle, natural))
}

fn decode_data_uri(uri: &str) -> Option<Vec<u8>> {
    let b64 = uri.split(',').nth(1)?;
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut nbits = 0u32;
    for c in b64.bytes() {
        if c == b'=' || c == b'\n' || c == b'\r' {
            continue;
        }
        let v = T.iter().position(|&t| t == c)? as u32;
        acc = (acc << 6) | v;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push((acc >> nbits) as u8);
        }
    }
    Some(out)
}

fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        if in_tag {
            if ch == '>' {
                in_tag = false;
                out.push(' ');
            }
        } else if ch == '<' {
            in_tag = true;
        } else {
            out.push(ch);
        }
    }
    out
}
