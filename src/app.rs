//! The LuxNotes GUI.
//!
//! Layout and component styling follow the Luxbox design system used by the
//! sibling projects (see `LuxPic/src/styles.css`): a toolbar of `.tbtn`
//! buttons grouped by hairline separators, a canvas with a dotted grid on
//! which the document floats as a page card, a `.statusbar`, `.toast`
//! notifications and `.empty-card`-style dialogs.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

use eframe::egui;

use crate::export;
use crate::i18n::{self, K};
use crate::markdown::{self, Document};
use crate::render::{self, Ctx, ImageCache, Theme};
use crate::settings::{DefaultExport, PageSize, Settings, ThemeMode};
use crate::update::{self, Release};

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Rendered,
    Plain,
    Source,
}

/// Status of the background update check.
enum UpdateState {
    Idle,
    Checking,
    Available(Release),
    UpToDate,
    Failed(String),
    Installing,
}

struct Toast {
    msg: String,
    /// Wall-clock deadline. Deliberately not frame-delta based: a toast that
    /// never expires would keep `request_repaint_after` alive and spin the
    /// whole render loop forever.
    until: std::time::Instant,
}

pub struct LuxNotesApp {
    settings: Settings,
    dark: bool,
    path: Option<PathBuf>,
    source: String,
    plain: String,
    doc: Document,
    /// Derived once when a file is opened — recomputing these over the whole
    /// document on every frame is what made scrolling sluggish.
    words: usize,
    chars: usize,
    headings: Vec<(u8, String, String)>,
    view: View,
    images: ImageCache,
    open_url: Option<String>,
    scroll_to: Option<String>,
    toast: Option<Toast>,
    show_help: bool,
    show_settings: bool,
    /// True until the first frame after a dialog was opened. The click that
    /// opens it lands outside the card, so outside-click dismissal has to
    /// ignore that one frame.
    help_first_frame: bool,
    settings_first_frame: bool,
    update_state: UpdateState,
    update_rx: Option<Receiver<Result<Option<Release>, String>>>,
    /// Set when an update has been staged. The window closes once this
    /// passes so the swap script can replace the executable — a running
    /// program cannot be overwritten on Windows.
    close_at: Option<std::time::Instant>,
    /// Set when the process was started with a file. The first frame and the
    /// focus request are then traced to `launch.log`, which is how a launch
    /// that produces no window can be told apart from one that never ran.
    trace: bool,
}

impl LuxNotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Option<PathBuf>) -> Self {
        let settings = Settings::load();
        i18n::init(settings.lang);
        install_fonts(&cc.egui_ctx);

        let mut app = Self {
            dark: settings.theme != ThemeMode::Light,
            settings,
            path: None,
            source: String::new(),
            plain: String::new(),
            doc: Document::default(),
            words: 0,
            chars: 0,
            headings: Vec::new(),
            view: View::Rendered,
            images: ImageCache::new(),
            open_url: None,
            scroll_to: None,
            toast: None,
            show_help: false,
            show_settings: false,
            help_first_frame: true,
            settings_first_frame: true,
            update_state: UpdateState::Idle,
            update_rx: None,
            close_at: None,
            trace: false,
        };

        app.trace = open.is_some();
        if let Some(p) = open {
            app.open_path(&p);
        }
        app
    }

    // -- file handling -----------------------------------------------------

    fn open_dialog(&mut self) {
        let picked = rfd::FileDialog::new()
            .set_title(i18n::t(K::DialogOpenTitle))
            .add_filter(
                i18n::t(K::FilterMarkdown),
                &["md", "markdown", "mdown", "txt"],
            )
            .add_filter(i18n::t(K::FilterAllFiles), &["*"])
            .pick_file();
        if let Some(p) = picked {
            self.open_path(&p);
        }
    }

    fn open_path(&mut self, p: &Path) {
        match std::fs::read_to_string(p) {
            Ok(src) => {
                self.doc = markdown::parse(&src);
                self.plain = export::to_text(&self.doc);
                self.words = self.doc.word_count();
                self.chars = self.doc.char_count();
                self.headings = self.doc.headings();
                self.source = src;
                self.path = Some(p.to_path_buf());
                self.images = ImageCache::new();
                self.scroll_to = None;
                let name = p
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let n = self.words.to_string();
                self.notify(i18n::tf(K::MsgOpened, &[("file", &name), ("n", &n)]));
            }
            Err(e) => self.notify(i18n::tf(K::MsgOpenFailed, &[("err", &e.to_string())])),
        }
    }

    fn notify(&mut self, msg: String) {
        self.toast = Some(Toast {
            msg,
            until: std::time::Instant::now() + std::time::Duration::from_secs(5),
        });
    }

    /// Flips a task list checkbox and writes the result back into the file.
    ///
    /// `start` is the source offset of the list item (see
    /// [`crate::markdown::ast::ListItem::start`]).
    fn toggle_task(&mut self, start: usize) {
        let Some(new_src) = markdown::flip_task_marker(&self.source, start) else {
            return;
        };
        if new_src == self.source {
            return;
        }

        let path = match &self.path {
            Some(p) => p.clone(),
            None => {
                self.notify(i18n::t(K::MsgNoFile).to_string());
                return;
            }
        };
        if let Err(e) = std::fs::write(&path, &new_src) {
            self.notify(i18n::tf(K::MsgOpenFailed, &[("err", &e.to_string())]));
            return;
        }

        self.doc = markdown::parse(&new_src);
        self.plain = export::to_text(&self.doc);
        self.words = self.doc.word_count();
        self.chars = self.doc.char_count();
        self.headings = self.doc.headings();
        self.source = new_src;
        // Deliberately *not* resetting `self.images`: only a checkbox marker
        // changed, the images are identical, and dropping the cache would
        // re-read and re-decode every picture in the document — which on a
        // software renderer costs seconds per click.
        self.scroll_to = None;
    }

    fn persist(&mut self) {
        self.settings.clamp();
        self.settings.save();
    }

    // -- export -------------------------------------------------------------

    fn export_to(&mut self, formats: &[&str]) {
        if self.source.trim().is_empty() {
            self.notify(i18n::t(K::MsgNoFile).to_string());
            return;
        }

        let base_dir = self.path.as_ref().and_then(|p| {
            p.parent()
                .map(|d| d.to_path_buf())
                .filter(|d| !d.as_os_str().is_empty())
        });

        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "document".to_string());

        // Destination: the configured folder, else beside the source file.
        let out_dir = match self.settings.export_dir.clone() {
            Some(d) if d.is_dir() => d,
            _ => match &self.path {
                Some(p) => p
                    .parent()
                    .map(|d| d.to_path_buf())
                    .filter(|d| !d.as_os_str().is_empty())
                    .unwrap_or_else(|| PathBuf::from(".")),
                None => match rfd::FileDialog::new()
                    .set_title(i18n::t(K::DialogExportTitle))
                    .set_file_name(format!("{stem}.pdf"))
                    .pick_file()
                {
                    Some(p) => p.parent().map(|d| d.to_path_buf()).unwrap_or_default(),
                    None => return,
                },
            },
        };

        let title = self.doc.title().unwrap_or_else(|| stem.clone());
        let mut done: Vec<String> = Vec::new();

        for f in formats {
            let result = match *f {
                "pdf" => {
                    let (w, h) = self.settings.pdf_page.mm();
                    let opts = export::PdfOptions {
                        title: title.clone(),
                        author: String::new(),
                        base_dir: base_dir.clone(),
                        page_w: w,
                        page_h: h,
                        margin: self.settings.pdf_margin_mm,
                    };
                    export::to_pdf(&self.doc, &opts).and_then(|bytes| {
                        let p = out_dir.join(format!("{stem}.pdf"));
                        std::fs::write(&p, bytes)
                            .map(|_| p)
                            .map_err(|e| e.to_string())
                    })
                }
                "html" => {
                    let opts = export::HtmlOptions {
                        base_dir: base_dir.clone(),
                        force_dark: self.settings.html_dark.or(Some(self.dark)),
                        embed_images: self.settings.embed_images,
                    };
                    let html = export::to_html(&self.doc, &title, &opts);
                    let p = out_dir.join(format!("{stem}.html"));
                    std::fs::write(&p, html).map(|_| p).map_err(|e| e.to_string())
                }
                "txt" => {
                    let p = out_dir.join(format!("{stem}.txt"));
                    std::fs::write(&p, export::to_text(&self.doc))
                        .map(|_| p)
                        .map_err(|e| e.to_string())
                }
                other => Err(format!("unknown format: {other}")),
            };

            match result {
                Ok(p) => done.push(format!("{} · {}", f.to_uppercase(), p.display())),
                Err(e) => {
                    self.notify(i18n::tf(K::MsgExportFailed, &[("err", &e)]));
                    return;
                }
            }
        }

        self.notify(i18n::tf(K::MsgExported, &[("list", &done.join("   "))]));
    }

    // -- updates ------------------------------------------------------------

    fn start_update_check(&mut self) {
        if matches!(self.update_state, UpdateState::Checking | UpdateState::Installing) {
            return;
        }
        self.update_state = UpdateState::Checking;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(update::check(env!("CARGO_PKG_VERSION")));
        });
        self.update_rx = Some(rx);
    }

    fn install_update(&mut self, release: Release) {
        self.update_state = UpdateState::Installing;
        self.notify(i18n::t(K::UpdateInstalling).to_string());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(update::install(&release).map(|_| Some(release)));
        });
        self.update_rx = Some(rx);
    }

    fn poll_update(&mut self) {
        let finished = match &self.update_rx {
            Some(rx) => match rx.try_recv() {
                Ok(v) => Some(v),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => Some(Err("aborted".to_string())),
            },
            None => None,
        };
        let Some(result) = finished else {
            return;
        };
        self.update_rx = None;

        // A finished `install` is reported as `Ok(Some(_))`, a finished check
        // as `Ok(Option<Release>)`; distinguish them by the current state.
        let installing = matches!(self.update_state, UpdateState::Installing);
        match result {
            Ok(Some(_)) if installing => {
                self.notify(i18n::t(K::UpdateDone).to_string());
                self.update_state = UpdateState::Idle;
                // A program cannot overwrite itself while it runs, so the
                // swap script can only work once this process is gone. Give
                // the toast a moment to be read, then close — the actual
                // closing happens in `update()`, because only there is the
                // viewport available.
                self.close_at =
                    Some(std::time::Instant::now() + std::time::Duration::from_millis(1500));
            }
            Ok(Some(release)) => {
                self.notify(i18n::tf(
                    K::UpdateAvailable,
                    &[("v", &release.version)],
                ));
                self.update_state = UpdateState::Available(release);
            }
            Ok(None) => {
                self.update_state = UpdateState::UpToDate;
            }
            Err(e) => {
                self.update_state = UpdateState::Failed(e);
            }
        }
    }

    // -- input --------------------------------------------------------------

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut open = false;
        let mut export = false;
        let mut dark = false;
        let mut toc = false;
        let mut help = false;
        let mut settings = false;
        let mut view: Option<View> = None;
        let mut zoom_in = false;
        let mut zoom_out = false;
        let mut zoom_reset = false;

        ctx.input_mut(|i| {
            let cmd = egui::Modifiers::COMMAND;
            if i.consume_key(cmd, egui::Key::O) {
                open = true;
            }
            if i.consume_key(cmd, egui::Key::S) {
                export = true;
            }
            if i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::D) {
                dark = true;
            }
            if i.consume_key(cmd, egui::Key::T) {
                toc = true;
            }
            if i.consume_key(cmd, egui::Key::H) {
                help = true;
            }
            if i.consume_key(cmd, egui::Key::Comma) {
                settings = true;
            }
            if i.consume_key(cmd, egui::Key::Num1) {
                view = Some(View::Rendered);
            }
            if i.consume_key(cmd, egui::Key::Num2) {
                view = Some(View::Plain);
            }
            if i.consume_key(cmd, egui::Key::Num3) {
                view = Some(View::Source);
            }
            if i.consume_key(cmd, egui::Key::Equals) || i.consume_key(cmd, egui::Key::Plus) {
                zoom_in = true;
            }
            if i.consume_key(cmd, egui::Key::Minus) {
                zoom_out = true;
            }
            if i.consume_key(cmd, egui::Key::Num0) {
                zoom_reset = true;
            }
        });

        if open {
            self.open_dialog();
        }
        if export {
            let formats: Vec<&str> = self.settings.default_export.formats().to_vec();
            self.export_to(&formats);
        }
        if dark {
            self.dark = !self.dark;
            self.settings.theme = if self.dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            self.persist();
        }
        if toc {
            self.settings.toc_open = !self.settings.toc_open;
            self.persist();
        }
        if help {
            self.show_help = !self.show_help;
        }
        if settings {
            self.show_settings = !self.show_settings;
        }
        if let Some(v) = view {
            self.view = v;
        }
        if zoom_in {
            self.settings.zoom = (self.settings.zoom + 0.1).min(2.5);
            self.persist();
        }
        if zoom_out {
            self.settings.zoom = (self.settings.zoom - 0.1).max(0.6);
            self.persist();
        }
        if zoom_reset {
            self.settings.zoom = 1.0;
            self.persist();
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(p) = dropped.into_iter().next() {
            self.open_path(&p);
        }
    }

    fn tick(&mut self) {
        if let Some(t) = &self.toast {
            if std::time::Instant::now() >= t.until {
                self.toast = None;
            }
        }
        self.poll_update();
    }

    // -- chrome -------------------------------------------------------------

    fn toolbar(&mut self, ctx: &egui::Context, theme: &Theme) {
        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::NONE
                    .fill(theme.panel)
                    .inner_margin(egui::Margin::symmetric(10, 7)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;

                    ui.menu_button(
                        egui::RichText::new(i18n::t(K::MenuFile)).size(13.0),
                        |ui| self.file_menu(ui),
                    );

                    sep(ui, theme);

                    for (n, (v, key)) in [
                        (View::Rendered, K::ViewRendered),
                        (View::Plain, K::ViewPlain),
                        (View::Source, K::ViewSource),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let label = egui::RichText::new(i18n::t(key)).size(13.0);
                        let resp = ui.selectable_value(&mut self.view, v, label);
                        if n == 0 {
                            resp.on_hover_text(i18n::t(K::MenuView));
                        }
                    }

                    sep(ui, theme);

                    let dark = self.dark;
                    if icon_btn(
                        ui,
                        theme,
                        move |p, r, fg, bg| paint_theme(p, r, fg, bg, dark),
                        self.dark,
                        i18n::t(K::ViewDark),
                    )
                    .clicked()
                    {
                        self.dark = !self.dark;
                        self.settings.theme = if self.dark {
                            ThemeMode::Dark
                        } else {
                            ThemeMode::Light
                        };
                        self.persist();
                    }
                    if icon_btn(ui, theme, paint_menu, self.settings.toc_open, i18n::t(K::ViewToc))
                        .clicked()
                    {
                        self.settings.toc_open = !self.settings.toc_open;
                        self.persist();
                    }

                    sep(ui, theme);

                    let mut lang = i18n::lang();
                    let lang_name = i18n::LANG_NAMES
                        .iter()
                        .find(|(l, _)| *l == lang)
                        .map(|(_, n)| *n)
                        .unwrap_or("Deutsch");
                    ui.menu_button(egui::RichText::new(lang_name).size(13.0), |ui| {
                        for (l, name) in i18n::LANG_NAMES {
                            if ui.selectable_value(&mut lang, l, name).clicked() {
                                i18n::set_lang(l);
                                self.settings.lang = Some(l);
                                self.persist();
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        if ui.button(i18n::t(K::ActShortcuts)).clicked() {
                            self.show_help = true;
                            ui.close_menu();
                        }
                        if ui.button(i18n::t(K::ActSettings)).clicked() {
                            self.show_settings = true;
                            ui.close_menu();
                        }
                        if ui.button(i18n::t(K::ActZoomReset)).clicked() {
                            self.settings.zoom = 1.0;
                            self.persist();
                            ui.close_menu();
                        }
                    })
                    .response
                    .on_hover_text(i18n::t(K::MenuLang));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;

                        ui.scope(|ui| {
                            let w = &mut ui.style_mut().visuals.widgets;
                            w.inactive.weak_bg_fill = theme.accent;
                            w.inactive.bg_stroke = egui::Stroke::new(1.0f32, theme.accent);
                            w.inactive.fg_stroke =
                                egui::Stroke::new(1.0f32, egui::Color32::WHITE);
                            for v in [&mut w.hovered, &mut w.active, &mut w.open] {
                                v.weak_bg_fill = theme.link;
                                v.bg_stroke = egui::Stroke::NONE;
                                v.fg_stroke = egui::Stroke::new(1.0f32, egui::Color32::WHITE);
                            }
                            ui.menu_button(
                                egui::RichText::new(i18n::t(K::MenuExport))
                                    .size(13.0)
                                    .strong(),
                                |ui| self.export_menu(ui),
                            );
                        });

                        if icon_btn(
                            ui,
                            theme,
                            paint_gear,
                            self.show_settings,
                            i18n::t(K::ActSettings),
                        )
                        .clicked()
                        {
                            self.show_settings = !self.show_settings;
                        }
                        if icon_btn(
                            ui,
                            theme,
                            paint_more,
                            self.show_help,
                            i18n::t(K::MenuMore),
                        )
                        .clicked()
                        {
                            self.show_help = !self.show_help;
                        }
                    });
                });
            });
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        let open_label = format!("{} …  {}+O", i18n::t(K::ActOpen), i18n::t(K::Mod));
        if ui.button(open_label).clicked() {
            self.open_dialog();
            ui.close_menu();
        }
        ui.separator();
        if ui.button(i18n::t(K::ActSettings)).clicked() {
            self.show_settings = true;
            ui.close_menu();
        }
        ui.separator();
        if ui.button(i18n::t(K::ActExit)).clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn export_menu(&mut self, ui: &mut egui::Ui) {
        if ui.button(i18n::t(K::ActExportPdf)).clicked() {
            self.export_to(&["pdf"]);
            ui.close_menu();
        }
        if ui.button(i18n::t(K::ActExportHtml)).clicked() {
            self.export_to(&["html"]);
            ui.close_menu();
        }
        if ui.button(i18n::t(K::ActExportTxt)).clicked() {
            self.export_to(&["txt"]);
            ui.close_menu();
        }
        ui.separator();
        let all_label = format!("{}  {}+S", i18n::t(K::ActExportAll), i18n::t(K::Mod));
        if ui.button(all_label).clicked() {
            self.export_to(&["pdf", "html", "txt"]);
            ui.close_menu();
        }
    }

    fn toc_panel(&mut self, ctx: &egui::Context, theme: &Theme) {
        if !self.settings.toc_open {
            return;
        }
        egui::SidePanel::left("toc")
            .resizable(true)
            .default_width(240.0)
            .width_range(170.0..=460.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme.panel)
                    .inner_margin(egui::Margin::symmetric(14, 14)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(i18n::t(K::TocTitle))
                        .size(11.0)
                        .strong()
                        .color(theme.muted),
                );
                ui.add_space(8.0);
                ui.painter().line_segment(
                    [
                        egui::pos2(ui.cursor().left(), ui.cursor().top() - 4.0),
                        egui::pos2(
                            ui.cursor().left() + ui.available_width(),
                            ui.cursor().top() - 4.0,
                        ),
                    ],
                    egui::Stroke::new(1.0f32, theme.border),
                );
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.headings.is_empty() {
                            ui.weak(i18n::t(K::TocEmpty));
                        }
                        for (level, text, slug) in &self.headings {
                            let level = *level;
                            let size = match level {
                                1 => 13.5,
                                2 => 13.0,
                                _ => 12.0,
                            };
                            let color = if level <= 2 {
                                theme.text
                            } else {
                                theme.muted
                            };
                            let label = egui::Label::new(
                                egui::RichText::new(text.as_str()).size(size).color(color),
                            )
                            .truncate();
                            let clicked = ui.add(label).on_hover_text(text);
                            if clicked.clicked() {
                                self.scroll_to = Some(slug.clone());
                                self.view = View::Rendered;
                            }
                            ui.add_space(if level <= 2 { 4.0 } else { 2.0 });
                        }
                    });
            });
    }

    fn canvas(&mut self, ctx: &egui::Context, theme: &Theme) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let full = ui.max_rect();

                // Page geometry, needed before painting so the dot grid can
                // skip the area the card covers.
                let page_w = self.settings.page_width.min(full.width() - 56.0);
                let card_left = full.left() + ((full.width() - page_w) * 0.5).max(0.0);

                // Paint the canvas only where the page card is not: the card is
                // drawn opaquely on top anyway, so filling underneath it would
                // blend the same pixels twice on every frame. On machines
                // without a GPU that is the single most expensive part.
                let card_top = full.top() + 26.0;
                let card_bottom = full.bottom();
                let card_right = card_left + page_w;
                let bands = [
                    // above the card
                    egui::Rect::from_min_max(full.min, egui::pos2(full.right(), card_top)),
                    // left of the card
                    egui::Rect::from_min_max(
                        egui::pos2(full.left(), card_top),
                        egui::pos2(card_left, card_bottom),
                    ),
                    // right of the card
                    egui::Rect::from_min_max(
                        egui::pos2(card_right, card_top),
                        egui::pos2(full.right(), card_bottom),
                    ),
                ];
                for band in bands {
                    ui.painter().rect_filled(band, egui::CornerRadius::same(0), theme.canvas);
                }
                paint_dot_grid(
                    ui.painter(),
                    full,
                    theme,
                    Some((card_left, card_left + page_w)),
                );

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    // A scrollbar that appears and disappears requests a
                    // repaint on every toggle; keep it steady.
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .show(ui, |ui| {
                        ui.add_space(26.0);

                        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                            // A blurred drop shadow would alpha-fill the whole
                            // card area a second time every frame, which is
                            // expensive without a GPU. A short strip below the
                            // card gives the same depth for almost no cost.
                            let top = ui.cursor().top();
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(card_left + 6.0, top + 3.0),
                                    egui::vec2(page_w - 12.0, 5.0),
                                ),
                                egui::CornerRadius::same(3),
                                egui::Color32::from_black_alpha(60),
                            );

                            egui::Frame::NONE
                                .fill(theme.page)
                                .corner_radius(12)
                                .stroke(egui::Stroke::new(1.0f32, theme.border))
                                .inner_margin(egui::Margin::symmetric(56, 46))
                                .show(ui, |ui| {
                                    // `page_w` is the *outer* width of the card:
                                    // fix the inner column to the remaining
                                    // width so the text neither overflows the
                                    // page nor stretches past it.
                                    ui.set_width((page_w - 112.0).max(120.0));
                                    // Force vertical flow: the frame otherwise
                                    // inherits a horizontal layout when the
                                    // surrounding widget is horizontal.
                                    ui.vertical(|ui| {
                                        self.page_content(ui, theme);
                                    });
                                });
                        });
                        ui.add_space(32.0);
                    });
            });
    }

    fn page_content(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        if self.source.trim().is_empty() {
            self.welcome(ui, theme);
            return;
        }

        match self.view {
            View::Rendered => {
                let mut toggle: Option<usize> = None;
                {
                    let mut ctx2 = Ctx {
                        theme,
                        base_dir: self
                            .path
                            .as_ref()
                            .and_then(|p| p.parent().map(|d| d.to_path_buf())),
                        images: &mut self.images,
                        open_url: &mut self.open_url,
                        scroll_to: &mut self.scroll_to,
                        toggle: &mut toggle,
                        text_scale: self.settings.text_scale,
                        line_spacing: self.settings.line_spacing,
                        show_images: self.settings.show_images,
                    };
                    render::show_document(ui, &mut ctx2, &self.doc);
                }
                if let Some(start) = toggle {
                    self.toggle_task(start);
                    // The state changed mid-frame; ask for the next one right
                    // away instead of waiting for the following input event.
                    ui.ctx().request_repaint();
                }
            }
            View::Plain => show_plain(ui, theme, &self.plain, self.settings.text_scale),
            View::Source => show_plain(ui, theme, &self.source, self.settings.text_scale),
        }
    }

    fn welcome(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let mut open_clicked = false;
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("LuxNotes")
                    .size(38.0)
                    .strong()
                    .color(theme.heading),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(i18n::t(K::WelcomeTagline))
                    .size(15.0)
                    .color(theme.muted),
            );
            ui.add_space(24.0);

            let btn = egui::Button::new(
                egui::RichText::new(i18n::t(K::WelcomeOpen))
                    .size(15.0)
                    .strong()
                    .color(egui::Color32::WHITE),
            )
            .min_size(egui::vec2(280.0, 42.0))
            .fill(theme.accent)
            .stroke(egui::Stroke::new(1.0f32, theme.accent))
            .corner_radius(10);
            open_clicked = ui.add(btn).clicked();

            ui.add_space(22.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                kbd(ui, theme, i18n::t(K::Mod));
                ui.label(egui::RichText::new("O").size(11.0).color(theme.muted));
                ui.label(egui::RichText::new("·").size(11.0).color(theme.muted));
                kbd(ui, theme, i18n::t(K::Mod));
                ui.label(egui::RichText::new("S").size(11.0).color(theme.muted));
                ui.label(egui::RichText::new("·").size(11.0).color(theme.muted));
                kbd(ui, theme, i18n::t(K::Mod));
                kbd(ui, theme, i18n::t(K::Shift));
                ui.label(egui::RichText::new("D").size(11.0).color(theme.muted));
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(i18n::t(K::WelcomeHintDrop))
                    .size(12.0)
                    .color(theme.muted),
            );
        });
        if open_clicked {
            self.open_dialog();
        }
    }

    fn status_bar(&mut self, ctx: &egui::Context, theme: &Theme) {
        egui::TopBottomPanel::bottom("status")
            .frame(
                egui::Frame::NONE
                    .fill(theme.panel)
                    .inner_margin(egui::Margin::symmetric(12, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;

                    let path = self
                        .path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(path).size(12.0).color(theme.muted),
                        )
                        .truncate(),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;

                        let count = i18n::tf(
                            K::Count,
                            &[
                                ("w", &self.words.to_string()),
                                ("c", &self.chars.to_string()),
                            ],
                        );
                        ui.label(egui::RichText::new(count).size(12.0).color(theme.muted));

                        ui.label(
                            egui::RichText::new(i18n::t(K::Zoom))
                                .size(12.0)
                                .color(theme.muted),
                        );
                        ui.add(
                            egui::Slider::new(&mut self.settings.zoom, 0.6..=2.5)
                                .fixed_decimals(2)
                                .show_value(false)
                                .logarithmic(false),
                        );
                    });
                });
            });
    }

    fn toast_ui(&mut self, ctx: &egui::Context, theme: &Theme) {
        let Some(msg) = self.toast.as_ref().map(|t| t.msg.clone()) else {
            return;
        };
        egui::Area::new(egui::Id::new("luxnotes.toast"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -44.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let resp = egui::Frame::NONE
                    .fill(egui::Color32::from_rgba_unmultiplied(10, 11, 14, 235))
                    .corner_radius(8)
                    .stroke(egui::Stroke::new(1.0f32, theme.border))
                    .inner_margin(egui::Margin::symmetric(15, 10))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&msg)
                                    .size(13.0)
                                    .color(egui::Color32::from_rgb(242, 242, 242)),
                            )
                            .wrap(),
                        );
                    });
                let rect = resp.response.rect;
                ui.painter().rect_filled(
                    egui::Rect::from_min_max(
                        rect.min,
                        egui::pos2(rect.left() + 3.0, rect.bottom()),
                    ),
                    egui::CornerRadius::same(2),
                    theme.accent,
                );
            });
    }

    // -- dialogs ------------------------------------------------------------

    fn help_ui(&mut self, ctx: &egui::Context, theme: &Theme, first_frame: bool) {
        // Dim the screen. Deliberately a plain painter and not an `Area`: a
        // full-screen Area occupies the same layer as the dialog card and
        // takes the pointer with it, which made every button inside the
        // dialog unclickable while Escape still worked.
        let screen = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("luxnotes.help.backdrop"),
        ))
        .rect_filled(
            screen,
            egui::CornerRadius::same(0),
            egui::Color32::from_black_alpha(120),
        );

        let mut close = false;
        // The card's real on-screen rect. Captured from the Frame inside the
        // closure — the Area's own response rect covers its full available
        // space, which would make every click look like it is inside.
        let mut card_rect = egui::Rect::NOTHING;
        egui::Area::new(egui::Id::new("luxnotes.help"))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                card_rect = egui::Frame::NONE
                    .fill(theme.panel)
                    .corner_radius(16)
                    .stroke(egui::Stroke::new(1.0f32, theme.border))
                    .inner_margin(egui::Margin::symmetric(54, 40))
                    .shadow(egui::Shadow {
                        offset: [0, 12],
                        blur: 22,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(115),
                    })
                    .show(ui, |ui| {
                        ui.set_min_width(460.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(i18n::t(K::HelpTitle))
                                    .size(22.0)
                                    .strong()
                                    .color(theme.heading),
                            );
                        });
                        ui.add_space(18.0);

                        let rows: [(Vec<&str>, K); 8] = [
                            (vec![i18n::t(K::Mod), "O"], K::HelpOpen),
                            (vec![i18n::t(K::Mod), "S"], K::HelpExport),
                            (vec![i18n::t(K::Mod), "1/2/3"], K::HelpViews),
                            (vec![i18n::t(K::Mod), "T"], K::HelpToc),
                            (vec![i18n::t(K::Mod), i18n::t(K::Shift), "D"], K::HelpDark),
                            (vec![i18n::t(K::Mod), "+/−/0"], K::HelpZoom),
                            (vec![i18n::t(K::Mod), ","], K::ActSettings),
                            (vec!["Esc"], K::HelpClose),
                        ];
                        for (keys, label) in rows {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                for k in keys {
                                    kbd(ui, theme, k);
                                }
                                ui.add_space(12.0);
                                ui.label(
                                    egui::RichText::new(i18n::t(label))
                                        .size(13.0)
                                        .color(theme.text),
                                );
                            });
                            ui.add_space(6.0);
                        }

                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            if ui.button(i18n::t(K::HelpClose)).clicked() {
                                close = true;
                            }
                        });
                    })
                    .response
                    .rect;
            });

        // Dismiss on a click outside the card. The frame the dialog opens is
        // skipped — that click is the one that opened it and lands outside.
        let clicked_outside = !first_frame
            && ctx.input(|i| i.pointer.any_click())
            && ctx
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|p| !card_rect.contains(p));

        if close || clicked_outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_help = false;
        }
    }

    /// The settings dialog, laid out as an `.empty-card` with sections.
    fn settings_ui(&mut self, ctx: &egui::Context, theme: &Theme, first_frame: bool) {
        // Same as the help dialog: a plain painter, not a full-screen `Area`,
        // so the dialog card keeps the pointer and its buttons stay clickable.
        let screen = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("luxnotes.settings.backdrop"),
        ))
        .rect_filled(
            screen,
            egui::CornerRadius::same(0),
            egui::Color32::from_black_alpha(120),
        );

        let mut close = false;
        let mut changed = false;
        // Real on-screen rect of the card, captured from the Frame (see
        // `help_ui` for why the Area's own response rect cannot be used).
        let mut card_rect = egui::Rect::NOTHING;
        egui::Area::new(egui::Id::new("luxnotes.settings"))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                card_rect = egui::Frame::NONE
                    .fill(theme.panel)
                    .corner_radius(16)
                    .stroke(egui::Stroke::new(1.0f32, theme.border))
                    .inner_margin(egui::Margin::symmetric(40, 30))
                    .shadow(egui::Shadow {
                        offset: [0, 12],
                        blur: 22,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(115),
                    })
                    .show(ui, |ui| {
                        ui.set_min_width(560.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(i18n::t(K::SettingsTitle))
                                    .size(22.0)
                                    .strong()
                                    .color(theme.heading),
                            );
                        });
                        ui.add_space(14.0);

                        egui::ScrollArea::vertical()
                            .max_height(screen.height() * 0.66)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                // ---------------- Sprache & Theme
                                section(ui, theme, i18n::t(K::SetSectionLang));

                                row(ui, theme, i18n::t(K::SetLanguage), |ui| {
                                    let mut lang =
                                        self.settings.lang.unwrap_or_else(i18n::lang);
                                    egui::ComboBox::from_id_salt("set.lang")
                                        .selected_text(
                                            i18n::LANG_NAMES
                                                .iter()
                                                .find(|(l, _)| *l == lang)
                                                .map(|(_, n)| *n)
                                                .unwrap_or(""),
                                        )
                                        .show_ui(ui, |ui| {
                                            for (l, name) in i18n::LANG_NAMES {
                                                if ui
                                                    .selectable_value(&mut lang, l, name)
                                                    .clicked()
                                                {
                                                    i18n::set_lang(l);
                                                    self.settings.lang = Some(l);
                                                    changed = true;
                                                }
                                            }
                                        });
                                });

                                row(ui, theme, i18n::t(K::SetTheme), |ui| {
                                    for (mode, key) in [
                                        (ThemeMode::Dark, K::ThemeDark),
                                        (ThemeMode::Light, K::ThemeLight),
                                        (ThemeMode::System, K::ThemeSystem),
                                    ] {
                                        let selected = self.settings.theme == mode;
                                        if ui
                                            .selectable_value(
                                                &mut self.settings.theme,
                                                mode,
                                                i18n::t(key),
                                            )
                                            .clicked()
                                        {
                                            self.dark = mode != ThemeMode::Light
                                                && (mode == ThemeMode::Dark
                                                    || system_is_dark(ctx));
                                            changed = true;
                                        }
                                        let _ = selected;
                                    }
                                });

                                changed |= ui
                                    .checkbox(
                                        &mut self.settings.toc_open,
                                        i18n::t(K::SetTocStart),
                                    )
                                    .changed();

                                ui.add_space(10.0);

                                // ---------------- Dokument & Lesen
                                section(ui, theme, i18n::t(K::SetSectionDoc));

                                changed |= slider_row(
                                    ui,
                                    theme,
                                    i18n::t(K::SetTextScale),
                                    &mut self.settings.text_scale,
                                    0.75..=1.8,
                                );
                                changed |= slider_row(
                                    ui,
                                    theme,
                                    i18n::t(K::SetLineSpacing),
                                    &mut self.settings.line_spacing,
                                    1.1..=2.2,
                                );
                                changed |= slider_row(
                                    ui,
                                    theme,
                                    i18n::t(K::SetPageWidth),
                                    &mut self.settings.page_width,
                                    520.0..=1400.0,
                                );
                                changed |= ui
                                    .checkbox(
                                        &mut self.settings.show_images,
                                        i18n::t(K::SetShowImages),
                                    )
                                    .changed();

                                ui.add_space(10.0);

                                // ---------------- Export
                                section(ui, theme, i18n::t(K::SetSectionExport));

                                row(ui, theme, i18n::t(K::SetDefaultExport), |ui| {
                                    let labels = [
                                        (DefaultExport::Pdf, "PDF"),
                                        (DefaultExport::Html, "HTML"),
                                        (DefaultExport::Txt, "TXT"),
                                        (DefaultExport::All, "PDF + HTML + TXT"),
                                    ];
                                    let current = labels
                                        .iter()
                                        .find(|(v, _)| *v == self.settings.default_export)
                                        .map(|(_, l)| *l)
                                        .unwrap_or("");
                                    egui::ComboBox::from_id_salt("set.export")
                                        .selected_text(current)
                                        .show_ui(ui, |ui| {
                                            for (v, l) in labels {
                                                if ui
                                                    .selectable_value(
                                                        &mut self.settings.default_export,
                                                        v,
                                                        l,
                                                    )
                                                    .clicked()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        });
                                });

                                row(ui, theme, i18n::t(K::SetExportDir), |ui| {
                                    let label = self
                                        .settings
                                        .export_dir
                                        .as_ref()
                                        .map(|d| d.display().to_string())
                                        .unwrap_or_else(|| {
                                            i18n::t(K::SetExportDirAuto).to_string()
                                        });
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(label).size(12.0),
                                        )
                                        .truncate(),
                                    );
                                    if ui.button(i18n::t(K::SetExportDirPick)).clicked() {
                                        if let Some(d) =
                                            rfd::FileDialog::new().pick_folder()
                                        {
                                            self.settings.export_dir = Some(d);
                                            changed = true;
                                        }
                                    }
                                    if self.settings.export_dir.is_some()
                                        && ui.button("×").clicked()
                                    {
                                        self.settings.export_dir = None;
                                        changed = true;
                                    }
                                });

                                row(ui, theme, i18n::t(K::SetHtmlDark), |ui| {
                                    let options = [
                                        (None, i18n::t(K::SetHtmlDarkAuto)),
                                        (Some(true), i18n::t(K::ThemeDark)),
                                        (Some(false), i18n::t(K::ThemeLight)),
                                    ];
                                    let current = options
                                        .iter()
                                        .find(|(v, _)| *v == self.settings.html_dark)
                                        .map(|(_, l)| l.to_string())
                                        .unwrap_or_default();
                                    egui::ComboBox::from_id_salt("set.html")
                                        .selected_text(current)
                                        .show_ui(ui, |ui| {
                                            for (v, l) in options {
                                                if ui
                                                    .selectable_value(
                                                        &mut self.settings.html_dark,
                                                        v,
                                                        l,
                                                    )
                                                    .clicked()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        });
                                });

                                changed |= ui
                                    .checkbox(
                                        &mut self.settings.embed_images,
                                        i18n::t(K::SetEmbedImages),
                                    )
                                    .changed();

                                row(ui, theme, i18n::t(K::SetPdfPage), |ui| {
                                    egui::ComboBox::from_id_salt("set.pdfpage")
                                        .selected_text(
                                            if self.settings.pdf_page == PageSize::A4 {
                                                "A4"
                                            } else {
                                                "Letter"
                                            },
                                        )
                                        .show_ui(ui, |ui| {
                                            for (v, l) in
                                                [(PageSize::A4, "A4"), (PageSize::Letter, "Letter")]
                                            {
                                                if ui
                                                    .selectable_value(
                                                        &mut self.settings.pdf_page,
                                                        v,
                                                        l,
                                                    )
                                                    .clicked()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        });
                                    ui.add_space(18.0);
                                    ui.label(
                                        egui::RichText::new(i18n::t(K::SetPdfMargin))
                                            .size(12.0)
                                            .color(theme.muted),
                                    );
                                    changed |= ui
                                        .add(
                                            egui::Slider::new(
                                                &mut self.settings.pdf_margin_mm,
                                                5.0..=50.0,
                                            )
                                            .fixed_decimals(0)
                                            .suffix(" mm"),
                                        )
                                        .changed();
                                });

                                ui.add_space(10.0);

                                // ---------------- Info & Updates
                                section(ui, theme, i18n::t(K::SetSectionInfo));
                                self.update_row(ui, theme, &mut close);
                            });

                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if ui.button(i18n::t(K::SetReset)).clicked() {
                                self.settings = Settings::default();
                                self.settings.lang = Some(i18n::lang());
                                self.dark = true;
                                changed = true;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(i18n::t(K::HelpClose)).clicked() {
                                        close = true;
                                    }
                                },
                            );
                        });
                    })
                    .response
                    .rect;
            });

        if changed {
            self.persist();
        }
        // Same dismissal rule as the help dialog: a click outside the card
        // closes it, except for the click that opened it.
        let clicked_outside = !first_frame
            && ctx.input(|i| i.pointer.any_click())
            && ctx
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|p| !card_rect.contains(p));
        if close || clicked_outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if changed {
                self.notify(i18n::t(K::SetSaved).to_string());
            }
            self.show_settings = false;
        }
    }

    /// Version display plus the update check / install controls.
    fn update_row(&mut self, ui: &mut egui::Ui, theme: &Theme, _close: &mut bool) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(i18n::t(K::CurrentVersion))
                    .size(12.0)
                    .color(theme.muted),
            );
            ui.label(
                egui::RichText::new(env!("CARGO_PKG_VERSION"))
                    .size(12.0)
                    .strong()
                    .color(theme.text),
            );
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            let busy = matches!(
                self.update_state,
                UpdateState::Checking | UpdateState::Installing
            );
            if ui
                .add_enabled(!busy, egui::Button::new(i18n::t(K::UpdateCheck)))
                .clicked()
            {
                self.start_update_check();
            }

            match &self.update_state {
                UpdateState::Idle => {}
                UpdateState::Checking => {
                    ui.spinner();
                    ui.label(
                        egui::RichText::new(i18n::t(K::UpdateChecking))
                            .size(12.0)
                            .color(theme.muted),
                    );
                }
                UpdateState::UpToDate => {
                    ui.label(
                        egui::RichText::new(i18n::tf(
                            K::UpdateNone,
                            &[("v", env!("CARGO_PKG_VERSION"))],
                        ))
                        .size(12.0)
                        .color(theme.muted),
                    );
                }
                UpdateState::Failed(e) => {
                    let e = e.clone();
                    ui.label(
                        egui::RichText::new(i18n::tf(K::UpdateFailed, &[("err", &e)]))
                            .size(12.0)
                            .color(theme.accent_warm),
                    );
                }
                UpdateState::Installing => {
                    ui.spinner();
                    ui.label(
                        egui::RichText::new(i18n::t(K::UpdateInstalling))
                            .size(12.0)
                            .color(theme.muted),
                    );
                }
                UpdateState::Available(release) => {
                    let v = release.version.clone();
                    let title = release.title.clone();
                    ui.label(
                        egui::RichText::new(i18n::tf(K::UpdateAvailable, &[("v", &v)]))
                            .size(12.0)
                            .strong()
                            .color(theme.accent_warm),
                    )
                    .on_hover_text(title);
                    if ui.button(i18n::t(K::UpdateOpenRelease)).clicked() {
                        let url = release.url.clone();
                        open_url(&url);
                    }
                    let has_asset = release.asset_url.is_some();
                    let btn = ui.add_enabled(
                        has_asset,
                        egui::Button::new(i18n::t(K::UpdateInstall)),
                    );
                    let btn = if has_asset {
                        btn.on_hover_text(release.asset_name.clone())
                    } else {
                        btn.on_disabled_hover_text(i18n::t(K::UpdateNoAsset))
                    };
                    if btn.clicked() {
                        self.install_update(release.clone());
                    }
                }
            }
        });

        if let UpdateState::Available(release) = &self.update_state {
            if !release.notes.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(release.notes.clone())
                        .size(11.5)
                        .color(theme.muted),
                );
            }
        }
    }
}

impl eframe::App for LuxNotesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // First frame of a launch that was handed a file: record that a
        // window exists after all, and pull it to the front. A launch from
        // the Start menu search can leave it behind other windows, because
        // the launcher is already gone by the time the window is created and
        // nothing else takes the foreground on our behalf.
        if self.trace {
            self.trace = false;
            crate::log_event("first frame - window is up");
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        self.handle_shortcuts(ctx);
        self.handle_dropped_files(ctx);
        self.tick();

        // ThemeMode::System follows the OS preference.
        if self.settings.theme == ThemeMode::System {
            self.dark = system_is_dark(ctx);
        }

        ctx.set_zoom_factor(self.settings.zoom);

        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        theme.apply_to_visuals(self.dark, &mut visuals);
        ctx.set_visuals(visuals);

        self.toolbar(ctx, &theme);
        self.status_bar(ctx, &theme);
        self.toc_panel(ctx, &theme);
        self.canvas(ctx, &theme);
        self.toast_ui(ctx, &theme);
        if self.show_help {
            let first = std::mem::replace(&mut self.help_first_frame, false);
            self.help_ui(ctx, &theme, first);
        } else {
            self.help_first_frame = true;
        }
        if self.show_settings {
            let first = std::mem::replace(&mut self.settings_first_frame, false);
            self.settings_ui(ctx, &theme, first);
        } else {
            self.settings_first_frame = true;
        }

        if let Some(url) = self.open_url.take() {
            open_url(&url);
            self.notify(i18n::tf(K::MsgLinkOpened, &[("url", &url)]));
        }

        // Time is up: hand the window back so the updater script can replace
        // the executable and start the new version.
        if self.close_at.is_some_and(|t| std::time::Instant::now() >= t) {
            self.close_at = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        if self.toast.is_some() || self.update_rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn system_is_dark(ctx: &egui::Context) -> bool {
    ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(true)
}

/// Hairline group separator (`.group-sep`).
fn sep(ui: &mut egui::Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 26.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(0), theme.border);
    ui.add_space(5.0);
}

/// Section heading inside the settings card.
fn section(ui: &mut egui::Ui, theme: &Theme, title: &str) {
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(title.to_uppercase())
            .size(10.5)
            .strong()
            .color(theme.muted),
    );
    ui.add_space(2.0);
    let y = ui.cursor().top();
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [egui::pos2(r.left(), y), egui::pos2(r.right(), y)],
        egui::Stroke::new(1.0f32, theme.border),
    );
    ui.add_space(8.0);
}

/// A labelled row inside the settings card.
fn row(
    ui: &mut egui::Ui,
    theme: &Theme,
    label: &str,
    add: impl FnOnce(&mut egui::Ui) -> (),
) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [160.0, 20.0],
            egui::Label::new(egui::RichText::new(label).size(12.5).color(theme.text)),
        );
        add(ui);
    });
    ui.add_space(6.0);
}

/// A labelled slider row; returns true when the value changed.
fn slider_row(
    ui: &mut egui::Ui,
    theme: &Theme,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_sized(
            [160.0, 20.0],
            egui::Label::new(egui::RichText::new(label).size(12.5).color(theme.text)),
        );
        changed = ui
            .add(egui::Slider::new(value, range).fixed_decimals(2))
            .changed();
    });
    ui.add_space(6.0);
    changed
}

/// `.tbtn` icon button.
fn icon_btn(
    ui: &mut egui::Ui,
    theme: &Theme,
    icon: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32, egui::Color32),
    selected: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
    let hovered = resp.hovered();
    let bg = if selected {
        Some(theme.accent_soft)
    } else if hovered {
        Some(theme.panel_2)
    } else {
        None
    };
    if let Some(bg) = bg {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(7), bg);
    }
    if selected {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            egui::CornerRadius::same(7),
            egui::Stroke::new(1.0f32, theme.accent_border),
            egui::StrokeKind::Inside,
        );
    }
    let fg = if selected {
        theme.link
    } else if hovered {
        theme.text
    } else {
        theme.muted
    };
    let surface = bg.map(|b| over(b, theme.panel)).unwrap_or(theme.panel);
    icon(ui.painter(), rect, fg, surface);
    resp.on_hover_text(tooltip)
}

/// Alpha-composites `fg` over `bg` (both premultiplied).
fn over(fg: egui::Color32, bg: egui::Color32) -> egui::Color32 {
    let a = fg.a() as f32 / 255.0;
    let mix =
        |f: u8, b: u8| (f as f32 + b as f32 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
    egui::Color32::from_rgba_premultiplied(
        mix(fg.r(), bg.r()),
        mix(fg.g(), bg.g()),
        mix(fg.b(), bg.b()),
        255,
    )
}

fn paint_menu(painter: &egui::Painter, rect: egui::Rect, fg: egui::Color32, _bg: egui::Color32) {
    let c = rect.center();
    for dy in [-5.0f32, 0.0, 5.0] {
        painter.line_segment(
            [
                egui::pos2(c.x - 7.5, c.y + dy),
                egui::pos2(c.x + 7.5, c.y + dy),
            ],
            egui::Stroke::new(1.8f32, fg),
        );
    }
}

fn paint_more(painter: &egui::Painter, rect: egui::Rect, fg: egui::Color32, _bg: egui::Color32) {
    let c = rect.center();
    for dx in [-6.0f32, 0.0, 6.0] {
        painter.circle_filled(egui::pos2(c.x + dx, c.y), 1.9, fg);
    }
}

/// A cog: ring plus eight teeth.
fn paint_gear(painter: &egui::Painter, rect: egui::Rect, fg: egui::Color32, bg: egui::Color32) {
    let c = rect.center();
    painter.circle_filled(egui::pos2(c.x, c.y), 8.2, fg);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let (s, co) = (a.sin(), a.cos());
        painter.line_segment(
            [
                egui::pos2(c.x + co * 6.4, c.y + s * 6.4),
                egui::pos2(c.x + co * 9.6, c.y + s * 9.6),
            ],
            egui::Stroke::new(3.2f32, fg),
        );
    }
    painter.circle_filled(egui::pos2(c.x, c.y), 3.4, bg);
}

fn paint_theme(painter: &egui::Painter, rect: egui::Rect, fg: egui::Color32, bg: egui::Color32, dark: bool) {
    let c = rect.center();
    if dark {
        const R: f32 = 7.6;
        painter.circle_filled(egui::pos2(c.x, c.y), R, fg);
        painter.circle_filled(egui::pos2(c.x + 5.2, c.y - 4.0), R * 0.93, bg);
    } else {
        painter.circle_filled(egui::pos2(c.x, c.y), 3.6, fg);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            let (s, co) = (a.sin(), a.cos());
            painter.line_segment(
                [
                    egui::pos2(c.x + co * 5.6, c.y + s * 5.6),
                    egui::pos2(c.x + co * 8.4, c.y + s * 8.4),
                ],
                egui::Stroke::new(1.7f32, fg),
            );
        }
    }
}

/// A `.kbd` chip.
fn kbd(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    let galley = ui.fonts(|f| {
        f.layout_job(egui::text::LayoutJob::simple_singleline(
            text.to_string(),
            egui::FontId::new(11.0, egui::FontFamily::Proportional),
            egui::Color32::PLACEHOLDER,
        ))
    });
    let size = galley.size() + egui::vec2(12.0, 5.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let bg = if theme.canvas == egui::Color32::from_rgb(14, 15, 19) {
        egui::Color32::from_white_alpha(20)
    } else {
        egui::Color32::from_black_alpha(18)
    };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(5), bg);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        egui::CornerRadius::same(5),
        egui::Stroke::new(1.0f32, theme.border),
        egui::StrokeKind::Inside,
    );
    ui.painter().line_segment(
        [
            egui::pos2(rect.left() + 0.5, rect.bottom() - 1.0),
            egui::pos2(rect.right() - 0.5, rect.bottom() - 1.0),
        ],
        egui::Stroke::new(1.6f32, theme.border),
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, theme.text);
}

/// The dotted grid of the canvas (`.content` background in LuxPic).
///
/// Drawn as small squares rather than circles: at this size they are
/// indistinguishable, but a square is two triangles where a circle is a dozen,
/// and this is painted over the whole window every frame.
fn paint_dot_grid(painter: &egui::Painter, rect: egui::Rect, theme: &Theme, skip_x: Option<(f32, f32)>) {
    const STEP: f32 = 22.0;
    const DOT: f32 = 2.0;
    let mut y = rect.top() + STEP * 0.5;
    while y < rect.bottom() {
        let mut x = rect.left() + STEP * 0.5;
        while x < rect.right() {
            let behind_page = skip_x.map(|(a, b)| x >= a && x <= b).unwrap_or(false);
            if !behind_page {
                painter.rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(x - DOT * 0.5, y - DOT * 0.5),
                        egui::vec2(DOT, DOT),
                    ),
                    egui::CornerRadius::same(0),
                    theme.dot,
                );
            }
            x += STEP;
        }
        y += STEP;
    }
}

fn show_plain(ui: &mut egui::Ui, theme: &Theme, text: &str, scale: f32) {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    job.wrap.break_anywhere = true;
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::new(13.0 * scale, egui::FontFamily::Name("mono".into())),
            color: theme.text,
            ..Default::default()
        },
    );
    ui.add(egui::Label::new(job).wrap());
}

fn open_url(url: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = url;
    }
}

/// Registers the document typefaces and points egui's own UI text at them.
fn install_fonts(ctx: &egui::Context) {
    let Ok(set) = crate::fonts::load_fonts() else {
        return;
    };

    let mut f = egui::FontDefinitions::default();
    f.font_data
        .insert("body".into(), Arc::new(egui::FontData::from_owned(set.regular)));
    f.font_data.insert(
        "body-bold".into(),
        Arc::new(egui::FontData::from_owned(set.bold)),
    );
    f.font_data.insert(
        "body-italic".into(),
        Arc::new(egui::FontData::from_owned(set.italic)),
    );
    f.font_data.insert(
        "body-bolditalic".into(),
        Arc::new(egui::FontData::from_owned(set.bold_italic)),
    );
    f.font_data
        .insert("mono".into(), Arc::new(egui::FontData::from_owned(set.mono)));
    f.font_data.insert(
        "mono-bold".into(),
        Arc::new(egui::FontData::from_owned(set.mono_bold)),
    );

    for (key, name) in [
        ("body", "body"),
        ("body-bold", "body-bold"),
        ("body-italic", "body-italic"),
        ("body-bolditalic", "body-bolditalic"),
        ("mono", "mono"),
        ("mono-bold", "mono-bold"),
    ] {
        f.families
            .insert(egui::FontFamily::Name(key.into()), vec![name.to_string()]);
    }

    if let Some(list) = f.families.get(&egui::FontFamily::Proportional).cloned() {
        let mut v = vec!["body".to_string()];
        v.extend(list);
        f.families.insert(egui::FontFamily::Proportional, v);
    }
    if let Some(list) = f.families.get(&egui::FontFamily::Monospace).cloned() {
        let mut v = vec!["mono".to_string()];
        v.extend(list);
        f.families.insert(egui::FontFamily::Monospace, v);
    }

    ctx.set_fonts(f);
}
