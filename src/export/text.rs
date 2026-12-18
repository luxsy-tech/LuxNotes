//! Markdown -> readable plain text.

use crate::markdown::ast::{plain, Align, Block, Document, Inline, ListItem};

pub fn to_text(doc: &Document) -> String {
    let mut out = String::new();
    write_blocks(&doc.blocks, 0, &mut out);
    // tidy up: max one blank line in a row, no leading blank lines
    tidy(&out)
}

fn write_blocks(blocks: &[Block], indent: usize, out: &mut String) {
    for (i, b) in blocks.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        write_block(b, indent, out);
    }
}

fn write_block(b: &Block, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    match b {
        Block::Heading { level, inlines } => {
            let text = plain(inlines);
            let text = text.trim();
            if text.is_empty() {
                return;
            }
            out.push_str(&pad);
            match level {
                1 => {
                    out.push_str(&text.to_uppercase());
                    out.push('\n');
                    out.push_str(&pad);
                    out.push_str(&"=".repeat(text.chars().count().min(72)));
                }
                2 => {
                    out.push_str(text);
                    out.push('\n');
                    out.push_str(&pad);
                    out.push_str(&"-".repeat(text.chars().count().min(72)));
                }
                3 => {
                    out.push_str("### ");
                    out.push_str(text);
                }
                4 => {
                    out.push_str("#### ");
                    out.push_str(text);
                }
                _ => {
                    out.push_str("> ");
                    out.push_str(text);
                }
            }
            out.push('\n');
        }

        Block::Paragraph(inlines) => {
            let text = wrap(&inline_text(inlines), width_for(indent));
            for line in text.lines() {
                out.push_str(&pad);
                out.push_str(line);
                out.push('\n');
            }
        }

        Block::CodeBlock { code, .. } => {
            out.push_str(&pad);
            out.push_str("```\n");
            for line in code.lines() {
                out.push_str(&pad);
                out.push_str("    ");
                out.push_str(line);
                out.push('\n');
            }
            out.push_str(&pad);
            out.push_str("```\n");
        }

        Block::Quote(inner) => {
            let mut sub = String::new();
            write_blocks(inner, 0, &mut sub);
            for line in sub.lines() {
                out.push_str(&pad);
                out.push_str("> ");
                out.push_str(line);
                out.push('\n');
            }
        }

        Block::List { ordered, start, items } => {
            let mut n = *start;
            for item in items {
                let marker = if *ordered {
                    let m = format!("{n}. ");
                    n += 1;
                    m
                } else {
                    "- ".to_string()
                };
                write_list_item(item, &marker, indent, out);
            }
        }

        Block::Rule => {
            out.push_str(&pad);
            out.push_str(&"-".repeat(48));
            out.push('\n');
        }

        Block::Table { aligns, head, rows } => {
            write_table(aligns, head, rows, indent, out);
        }

        Block::Html(html) => {
            let stripped = strip_tags(html);
            for line in stripped.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                out.push_str(&pad);
                out.push_str(line);
                out.push('\n');
            }
        }

        Block::FootnoteDef { label, blocks } => {
            out.push_str(&pad);
            out.push('[');
            out.push_str(label);
            out.push_str("] ");
            let mut sub = String::new();
            write_blocks(blocks, 0, &mut sub);
            out.push_str(sub.trim_start());
            out.push('\n');
        }
    }
}

fn write_list_item(item: &ListItem, marker: &str, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    let inner_indent = indent + marker.chars().count();

    let mut sub = String::new();
    write_blocks(&item.blocks, 0, &mut sub);
    let sub = sub.trim_end().to_string();

    let check = match item.checked {
        Some(true) => "[x] ",
        Some(false) => "[ ] ",
        None => "",
    };

    for (i, line) in sub.lines().enumerate() {
        if i == 0 {
            out.push_str(&pad);
            out.push_str(marker);
            out.push_str(check);
            out.push_str(line);
            out.push('\n');
        } else if line.is_empty() {
            out.push('\n');
        } else {
            out.push_str(&" ".repeat(inner_indent));
            out.push_str(line);
            out.push('\n');
        }
    }
    if sub.is_empty() {
        out.push_str(&pad);
        out.push_str(marker);
        out.push_str(check);
        out.push('\n');
    }
}

fn write_table(
    aligns: &[Align],
    head: &[Vec<Inline>],
    rows: &[Vec<Vec<Inline>>],
    indent: usize,
    out: &mut String,
) {
    let cols = head
        .len()
        .max(rows.iter().map(|r| r.len()).max().unwrap_or(0));
    if cols == 0 {
        return;
    }

    let cell_text = |cell: Option<&Vec<Inline>>| -> String {
        cell.map(|c| plain(c).trim().to_string())
            .unwrap_or_default()
    };

    let mut widths = vec![3usize; cols];
    for (i, h) in head.iter().enumerate() {
        widths[i] = widths[i].max(cell_text(Some(h)).chars().count());
    }
    for r in rows {
        for (i, c) in r.iter().enumerate() {
            widths[i] = widths[i].max(cell_text(Some(c)).chars().count());
        }
    }
    // keep the table inside a reasonable width
    let total: usize = widths.iter().sum::<usize>() + (cols - 1) * 3;
    if total > 110 {
        let scale = 110.0 / total as f32;
        for w in widths.iter_mut() {
            *w = ((*w as f32 * scale) as usize).max(3);
        }
    }

    let pad = " ".repeat(indent);
    let align_of = |i: usize| -> Align {
        aligns.get(i).copied().unwrap_or(Align::None)
    };

    let emit_row = |cells: Vec<String>, bold_rule: bool, out: &mut String| {
        out.push_str(&pad);
        out.push_str("| ");
        for (i, w) in widths.iter().enumerate() {
            let t = cells.get(i).cloned().unwrap_or_default();
            let t = truncate(&t, *w);
            let filled = match align_of(i) {
                Align::Right => format!("{:>w$}", t, w = w),
                Align::Center => {
                    let space = w.saturating_sub(t.chars().count());
                    let left = space / 2;
                    format!("{}{}{}", " ".repeat(left), t, " ".repeat(space - left))
                }
                _ => format!("{:<w$}", t, w = w),
            };
            out.push_str(&filled);
            out.push_str(" | ");
        }
        out.push('\n');
        if bold_rule {
            out.push_str(&pad);
            out.push_str("|");
            for w in &widths {
                out.push_str(&"-".repeat(w + 2));
                out.push('|');
            }
            out.push('\n');
        }
    };

    if !head.is_empty() {
        let cells: Vec<String> = head.iter().map(|h| cell_text(Some(h))).collect();
        emit_row(cells, true, out);
    }
    for r in rows {
        let cells: Vec<String> = (0..cols).map(|i| cell_text(r.get(i))).collect();
        emit_row(cells, false, out);
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

// ---------------------------------------------------------------------------
// Inline -> text
// ---------------------------------------------------------------------------

fn inline_text(inlines: &[Inline]) -> String {
    let mut s = String::new();
    push_inline(inlines, &mut s);
    s
}

fn push_inline(inlines: &[Inline], out: &mut String) {
    for i in inlines {
        match i {
            Inline::Text(t) => out.push_str(t),
            Inline::Code(t) => {
                out.push('`');
                out.push_str(t);
                out.push('`');
            }
            Inline::Emph(k) => {
                out.push('_');
                push_inline(k, out);
                out.push('_');
            }
            Inline::Strong(k) => {
                out.push('*');
                push_inline(k, out);
                out.push('*');
            }
            Inline::Strike(k) => {
                out.push_str("~~");
                push_inline(k, out);
                out.push_str("~~");
            }
            Inline::Link {
                dest,
                children,
                title: _,
            } => {
                let label = plain(children);
                if label.trim().is_empty() || label.trim() == dest.trim() {
                    out.push_str(dest);
                } else {
                    out.push_str(&label);
                    out.push_str(" <");
                    out.push_str(dest);
                    out.push('>');
                }
            }
            Inline::Image { dest, alt, .. } => {
                let label = plain(alt);
                out.push('[');
                if label.trim().is_empty() {
                    out.push_str("image");
                } else {
                    out.push_str(&label);
                }
                out.push_str(": ");
                out.push_str(dest);
                out.push(']');
            }
            Inline::SoftBreak => out.push(' '),
            Inline::HardBreak => out.push('\n'),
            Inline::Html(h) => out.push_str(&strip_tags(h)),
            Inline::FootnoteRef(l) => {
                out.push('[');
                out.push_str(l);
                out.push(']');
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Small utilities
// ---------------------------------------------------------------------------

fn width_for(indent: usize) -> usize {
    88usize.saturating_sub(indent).max(32)
}

/// Greedy word wrap on whitespace.
fn wrap(text: &str, width: usize) -> String {
    let mut out = String::new();
    for para in text.split('\n') {
        if !out.is_empty() {
            out.push('\n');
        }
        if para.trim().is_empty() {
            continue;
        }
        let mut line_len = 0usize;
        for word in para.split_whitespace() {
            let w = word.chars().count();
            if line_len > 0 && line_len + 1 + w > width {
                out.push('\n');
                line_len = 0;
            } else if line_len > 0 {
                out.push(' ');
                line_len += 1;
            }
            out.push_str(word);
            line_len += w;
        }
    }
    out
}

fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut in_comment = false;
    let mut chars = html.chars().peekable();
    while let Some(c) = chars.next() {
        if in_comment {
            if c == '-' && chars.peek() == Some(&'-') {
                chars.next();
                if chars.peek() == Some(&'>') {
                    chars.next();
                    in_comment = false;
                }
            }
            continue;
        }
        if in_tag {
            if c == '>' {
                in_tag = false;
                out.push('\n');
            }
            continue;
        }
        if c == '<' {
            if chars.peek() == Some(&'!') {
                in_comment = true;
            } else {
                in_tag = true;
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn tidy(s: &str) -> String {
    let mut out = String::new();
    let mut blanks = 0;
    for line in s.lines() {
        if line.trim().is_empty() {
            blanks += 1;
            if blanks > 1 {
                continue;
            }
        } else {
            blanks = 0;
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.trim_start_matches('\n').to_string()
}
