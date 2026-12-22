//! A small, owned Markdown AST.
//!
//! Everything is parsed once from the raw source into this tree. The GUI
//! renderer and every exporter (plain text, HTML, PDF) work from this single
//! representation, so the output of all views stays consistent.

#[derive(Debug, Clone, Default)]
pub struct Document {
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone)]
pub enum Block {
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    CodeBlock {
        lang: Option<String>,
        code: String,
    },
    Quote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<ListItem>,
    },
    Rule,
    Table {
        aligns: Vec<Align>,
        head: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Html(String),
    FootnoteDef {
        label: String,
        blocks: Vec<Block>,
    },
}

#[derive(Debug, Clone)]
pub struct ListItem {
    /// `Some(true/false)` when the item is a GitHub-style task list entry.
    pub checked: Option<bool>,
    pub blocks: Vec<Block>,
    /// Byte offset where this item starts in the source. Used to write a
    /// toggled checkbox back into the file.
    pub start: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    None,
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub enum Inline {
    Text(String),
    Code(String),
    Emph(Vec<Inline>),
    Strong(Vec<Inline>),
    Strike(Vec<Inline>),
    Link {
        dest: String,
        title: String,
        children: Vec<Inline>,
    },
    Image {
        dest: String,
        title: String,
        alt: Vec<Inline>,
    },
    SoftBreak,
    HardBreak,
    Html(String),
    FootnoteRef(String),
}

// ---------------------------------------------------------------------------
// Helpers shared by several exporters
// ---------------------------------------------------------------------------

/// Concatenates the textual content of a list of inlines.
/// Images contribute their alt text, code spans their source.
pub fn plain(inlines: &[Inline]) -> String {
    let mut s = String::new();
    push_plain(inlines, &mut s);
    s
}

fn push_plain(inlines: &[Inline], out: &mut String) {
    for i in inlines {
        match i {
            Inline::Text(t) => out.push_str(t),
            Inline::Code(t) => out.push_str(t),
            Inline::Emph(k) | Inline::Strong(k) | Inline::Strike(k) => push_plain(k, out),
            Inline::Link { children, .. } => push_plain(children, out),
            Inline::Image { alt, .. } => push_plain(alt, out),
            Inline::SoftBreak => out.push(' '),
            Inline::HardBreak => out.push('\n'),
            Inline::Html(_) => {}
            Inline::FootnoteRef(l) => {
                out.push('[');
                out.push_str(l);
                out.push(']');
            }
        }
    }
}

/// Slugifies heading text for use as an HTML/PDF anchor id.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for c in ch.to_lowercase() {
                out.push(c);
            }
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        out.push_str("section");
    }
    out
}

impl Document {
    /// The first `#` heading of the document, if any. Used as default title.
    pub fn title(&self) -> Option<String> {
        for b in &self.blocks {
            if let Block::Heading { level, inlines } = b {
                if *level == 1 {
                    let t = plain(inlines);
                    if !t.trim().is_empty() {
                        return Some(t);
                    }
                }
            }
        }
        None
    }

    /// All headings, with their level and anchor id — powers the table of contents.
    pub fn headings(&self) -> Vec<(u8, String, String)> {
        let mut out = Vec::new();
        collect_headings(&self.blocks, &mut out);
        out
    }

    pub fn word_count(&self) -> usize {
        let mut s = String::new();
        collect_text(&self.blocks, &mut s);
        s.split_whitespace().count()
    }

    pub fn char_count(&self) -> usize {
        let mut s = String::new();
        collect_text(&self.blocks, &mut s);
        s.chars().count()
    }
}

fn collect_headings(blocks: &[Block], out: &mut Vec<(u8, String, String)>) {
    for b in blocks {
        match b {
            Block::Heading { level, inlines } => {
                let text = plain(inlines);
                out.push((*level, text.clone(), slug(&text)));
            }
            Block::Quote(inner) | Block::FootnoteDef { blocks: inner, .. } => {
                collect_headings(inner, out)
            }
            Block::List { items, .. } => {
                for it in items {
                    collect_headings(&it.blocks, out);
                }
            }
            _ => {}
        }
    }
}

fn collect_text(blocks: &[Block], out: &mut String) {
    for b in blocks {
        match b {
            Block::Heading { inlines, .. } | Block::Paragraph(inlines) => {
                out.push_str(&plain(inlines));
                out.push(' ');
            }
            Block::CodeBlock { code, .. } => {
                out.push_str(code);
                out.push(' ');
            }
            Block::Quote(inner) | Block::FootnoteDef { blocks: inner, .. } => {
                collect_text(inner, out)
            }
            Block::List { items, .. } => {
                for it in items {
                    collect_text(&it.blocks, out);
                }
            }
            Block::Table { head, rows, .. } => {
                for c in head {
                    out.push_str(&plain(c));
                    out.push(' ');
                }
                for r in rows {
                    for c in r {
                        out.push_str(&plain(c));
                        out.push(' ');
                    }
                }
            }
            Block::Html(_) | Block::Rule => {}
        }
    }
}
