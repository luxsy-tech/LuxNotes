//! Markdown -> self-contained HTML document.
//!
//! Images are inlined as base64 data URIs so the exported file can be moved
//! around or opened on another machine without losing its pictures.
//! The stylesheet contains both a light and a dark palette and follows
//! `prefers-color-scheme`, while `data-theme` forces one of them.

use std::path::Path;

use crate::markdown::ast::{plain, Align, Block, Document, Inline, ListItem};

pub struct HtmlOptions {
    /// Directory the markdown file lives in; used to resolve relative images.
    pub base_dir: Option<std::path::PathBuf>,
    /// `Some(true)` forces dark, `Some(light)` forces light, `None` = auto.
    pub force_dark: Option<bool>,
    /// Inline images as data URIs (default) or keep their original path.
    pub embed_images: bool,
}

impl Default for HtmlOptions {
    fn default() -> Self {
        Self {
            base_dir: None,
            force_dark: None,
            embed_images: true,
        }
    }
}

pub fn to_html(doc: &Document, title: &str, opts: &HtmlOptions) -> String {
    let mut body = String::new();
    write_blocks(&doc.blocks, opts, &mut body);

    let theme_attr = match opts.force_dark {
        Some(true) => " data-theme=\"dark\"",
        Some(false) => " data-theme=\"light\"",
        None => "",
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en"{theme}>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="LuxNotes">
<title>{title}</title>
<style>
{css}
</style>
</head>
<body>
<main class="md">
{body}
</main>
</body>
</html>
"#,
        theme = theme_attr,
        title = escape(title),
        css = STYLESHEET,
        body = body,
    )
}

// ---------------------------------------------------------------------------
// Block rendering
// ---------------------------------------------------------------------------

fn write_blocks(blocks: &[Block], opts: &HtmlOptions, out: &mut String) {
    for b in blocks {
        write_block(b, opts, out);
        out.push('\n');
    }
}

fn write_block(b: &Block, opts: &HtmlOptions, out: &mut String) {
    match b {
        Block::Heading { level, inlines } => {
            let text = plain(inlines);
            let id = crate::markdown::ast::slug(&text);
            out.push_str(&format!("<h{level} id=\"{id}\">", level = level, id = escape(&id)));
            write_inlines(inlines, opts, out);
            out.push_str(&format!("</h{level}>\n", level = level));
        }

        Block::Paragraph(inlines) => {
            out.push_str("<p>");
            write_inlines(inlines, opts, out);
            out.push_str("</p>\n");
        }

        Block::CodeBlock { lang, code } => {
            let class = match lang {
                Some(l) if !l.is_empty() => {
                    format!(" class=\"language-{}\"", escape(&l.split_whitespace().next().unwrap_or("").to_lowercase()))
                }
                _ => String::new(),
            };
            out.push_str(&format!("<pre><code{class}>"));
            out.push_str(&escape(code));
            if !code.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("</code></pre>\n");
        }

        Block::Quote(inner) => {
            out.push_str("<blockquote>\n");
            write_blocks(inner, opts, out);
            out.push_str("</blockquote>\n");
        }

        Block::List {
            ordered,
            start,
            items,
        } => {
            if *ordered {
                if *start != 1 {
                    out.push_str(&format!("<ol start=\"{start}\">\n"));
                } else {
                    out.push_str("<ol>\n");
                }
            } else {
                out.push_str("<ul>\n");
            }
            for item in items {
                write_list_item(item, opts, out);
            }
            out.push_str(if *ordered { "</ol>\n" } else { "</ul>\n" });
        }

        Block::Rule => out.push_str("<hr>\n"),

        Block::Table { aligns, head, rows } => {
            out.push_str("<table>\n");
            if !head.is_empty() {
                out.push_str("<thead>\n<tr>\n");
                for (i, cell) in head.iter().enumerate() {
                    let a = aligns.get(i).copied().unwrap_or(Align::None);
                    out.push_str(&format!("<th{}>", align_attr(a)));
                    write_inlines(cell, opts, out);
                    out.push_str("</th>\n");
                }
                out.push_str("</tr>\n</thead>\n");
            }
            if !rows.is_empty() {
                out.push_str("<tbody>\n");
                for row in rows {
                    out.push_str("<tr>\n");
                    for (i, cell) in row.iter().enumerate() {
                        let a = aligns.get(i).copied().unwrap_or(Align::None);
                        out.push_str(&format!("<td{}>", align_attr(a)));
                        write_inlines(cell, opts, out);
                        out.push_str("</td>\n");
                    }
                    out.push_str("</tr>\n");
                }
                out.push_str("</tbody>\n");
            }
            out.push_str("</table>\n");
        }

        Block::Html(html) => {
            out.push_str(html);
            out.push('\n');
        }

        Block::FootnoteDef { label, blocks } => {
            out.push_str(&format!(
                "<section class=\"footnote\" id=\"fn-{l}\">\n<p class=\"footnote-label\">[{l}]</p>\n",
                l = escape(label)
            ));
            write_blocks(blocks, opts, out);
            out.push_str("</section>\n");
        }
    }
}

fn write_list_item(item: &ListItem, opts: &HtmlOptions, out: &mut String) {
    out.push_str("<li");
    if item.checked.is_some() {
        out.push_str(" class=\"task\"");
    }
    out.push('>');
    if let Some(checked) = item.checked {
        out.push_str(&format!(
            "<input type=\"checkbox\" disabled{}> ",
            if checked { " checked" } else { "" }
        ));
    }

    // A single leading paragraph is emitted as inline content so the marker
    // stays on the same line instead of being pushed onto its own block.
    let mut rest = item.blocks.iter();
    match rest.next() {
        Some(Block::Paragraph(inlines)) => {
            write_inlines(inlines, opts, out);
            for b in rest {
                out.push('\n');
                write_block(b, opts, out);
            }
        }
        _ => {
            let mut inner = String::new();
            write_blocks(&item.blocks, opts, &mut inner);
            out.push_str(inner.trim_end());
        }
    }
    out.push_str("</li>\n");
}

// ---------------------------------------------------------------------------
// Inline rendering
// ---------------------------------------------------------------------------

fn write_inlines(inlines: &[Inline], opts: &HtmlOptions, out: &mut String) {
    for i in inlines {
        match i {
            Inline::Text(t) => out.push_str(&escape(t)),
            Inline::Code(t) => {
                out.push_str("<code>");
                out.push_str(&escape(t));
                out.push_str("</code>");
            }
            Inline::Emph(k) => {
                out.push_str("<em>");
                write_inlines(k, opts, out);
                out.push_str("</em>");
            }
            Inline::Strong(k) => {
                out.push_str("<strong>");
                write_inlines(k, opts, out);
                out.push_str("</strong>");
            }
            Inline::Strike(k) => {
                out.push_str("<del>");
                write_inlines(k, opts, out);
                out.push_str("</del>");
            }
            Inline::Link {
                dest,
                title,
                children,
            } => {
                out.push_str(&format!("<a href=\"{}\"", escape(dest)));
                if !title.is_empty() {
                    out.push_str(&format!(" title=\"{}\"", escape(title)));
                }
                out.push('>');
                write_inlines(children, opts, out);
                out.push_str("</a>");
            }
            Inline::Image { dest, title, alt } => {
                let src = resolve_image(dest, opts);
                out.push_str(&format!("<img src=\"{}\" alt=\"{}\"", escape(&src), escape(&plain(alt))));
                if !title.is_empty() {
                    out.push_str(&format!(" title=\"{}\"", escape(title)));
                }
                out.push_str(" loading=\"lazy\">");
            }
            Inline::SoftBreak => out.push('\n'),
            Inline::HardBreak => out.push_str("<br>\n"),
            Inline::Html(h) => out.push_str(h),
            Inline::FootnoteRef(l) => {
                out.push_str(&format!(
                    "<sup><a href=\"#fn-{l}\">{l}</a></sup>",
                    l = escape(l)
                ));
            }
        }
    }
}

fn align_attr(a: Align) -> &'static str {
    match a {
        Align::None => "",
        Align::Left => " style=\"text-align:left\"",
        Align::Center => " style=\"text-align:center\"",
        Align::Right => " style=\"text-align:right\"",
    }
}

fn resolve_image(dest: &str, opts: &HtmlOptions) -> String {
    if dest.starts_with("data:") || dest.starts_with("http://") || dest.starts_with("https://") {
        return dest.to_string();
    }
    let path = match &opts.base_dir {
        Some(dir) => dir.join(dest),
        None => Path::new(dest).to_path_buf(),
    };
    if !opts.embed_images {
        return path.to_string_lossy().replace('\\', "/");
    }
    match std::fs::read(&path) {
        Ok(bytes) => {
            let mime = match path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase())
                .as_deref()
            {
                Some("png") => "image/png",
                Some("jpg") | Some("jpeg") => "image/jpeg",
                Some("gif") => "image/gif",
                Some("svg") => "image/svg+xml",
                Some("webp") => "image/webp",
                Some("bmp") => "image/bmp",
                _ => "application/octet-stream",
            };
            format!("data:{mime};base64,{}", base64(&bytes))
        }
        Err(_) => path.to_string_lossy().replace('\\', "/"),
    }
}

// ---------------------------------------------------------------------------
// Small utilities
// ---------------------------------------------------------------------------

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            B64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

pub const STYLESHEET: &str = r#"
:root {
  --bg: #ffffff;
  --fg: #1f2328;
  --muted: #59636e;
  --accent: #0969da;
  --border: #d1d9e0;
  --code-bg: #f6f8fa;
  --quote-bg: #f6f8fa;
  --quote-bar: #d1d9e0;
  --table-stripe: #f6f8fa;
  --pre-fg: #1f2328;
}
[data-theme="dark"], :root:not([data-theme]) {
  color-scheme: light;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    --bg: #0d1117;
    --fg: #e6edf3;
    --muted: #9198a1;
    --accent: #4493f8;
    --border: #3d444d;
    --code-bg: #161b22;
    --quote-bg: #161b22;
    --quote-bar: #3d444d;
    --table-stripe: #161b22;
    --pre-fg: #e6edf3;
    color-scheme: dark;
  }
}
[data-theme="dark"] {
  --bg: #0d1117;
  --fg: #e6edf3;
  --muted: #9198a1;
  --accent: #4493f8;
  --border: #3d444d;
  --code-bg: #161b22;
  --quote-bg: #161b22;
  --quote-bar: #3d444d;
  --table-stripe: #161b22;
  --pre-fg: #e6edf3;
  color-scheme: dark;
}
[data-theme="light"] { color-scheme: light; }

* { box-sizing: border-box; }
html { -webkit-text-size-adjust: 100%; }
body {
  margin: 0;
  background: var(--bg);
  color: var(--fg);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Noto Sans",
               Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.65;
}
.md {
  max-width: 52rem;
  margin: 0 auto;
  padding: 3rem 1.5rem 5rem;
}
h1, h2, h3, h4, h5, h6 {
  line-height: 1.25;
  margin: 1.8em 0 0.6em;
  font-weight: 650;
}
h1 { font-size: 2.1em; padding-bottom: .3em; border-bottom: 1px solid var(--border); }
h2 { font-size: 1.55em; padding-bottom: .3em; border-bottom: 1px solid var(--border); }
h3 { font-size: 1.25em; }
h4 { font-size: 1.05em; }
h5, h6 { font-size: .95em; color: var(--muted); }
.md > :first-child { margin-top: 0; }
p, ul, ol, blockquote, pre, table { margin: 0 0 1em; }
a { color: var(--accent); text-decoration: underline; text-underline-offset: 2px; }
a:hover { text-decoration-thickness: 2px; }
code {
  background: var(--code-bg);
  border: 1px solid var(--border);
  border-radius: 5px;
  padding: .12em .35em;
  font-family: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas,
               "Liberation Mono", monospace;
  font-size: .875em;
}
pre {
  background: var(--code-bg);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 1rem 1.15rem;
  overflow-x: auto;
  line-height: 1.55;
}
pre code {
  background: none;
  border: 0;
  padding: 0;
  font-size: .875em;
  color: var(--pre-fg);
}
blockquote {
  margin-left: 0;
  padding: .2em 1.15em;
  color: var(--muted);
  background: var(--quote-bg);
  border-left: 4px solid var(--quote-bar);
  border-radius: 0 6px 6px 0;
}
blockquote > :last-child { margin-bottom: 0; }
ul, ol { padding-left: 1.7em; }
li { margin: .28em 0; }
li.task { list-style: none; margin-left: -1.25em; }
li.task input { margin-right: .45em; }
hr {
  border: 0;
  border-top: 1px solid var(--border);
  margin: 2.2em 0;
}
img {
  max-width: 100%;
  height: auto;
  border-radius: 8px;
  display: block;
  margin: .6em 0;
}
table {
  border-collapse: collapse;
  width: 100%;
  display: block;
  overflow-x: auto;
  font-size: .95em;
}
th, td {
  border: 1px solid var(--border);
  padding: .5em .75em;
  text-align: left;
  vertical-align: top;
}
thead th { background: var(--table-stripe); font-weight: 650; }
tbody tr:nth-child(2n) { background: var(--table-stripe); }
.footnote {
  border-top: 1px solid var(--border);
  margin-top: 2em;
  padding-top: .8em;
  font-size: .92em;
  color: var(--muted);
}
.footnote-label { font-weight: 650; margin-bottom: .2em; }
sub, sup { font-size: .75em; }
@media print {
  .md { max-width: none; padding: 0; }
  pre { white-space: pre-wrap; }
}
"#;
