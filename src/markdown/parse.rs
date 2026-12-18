//! pulldown-cmark event stream -> [`crate::markdown::ast`] tree.

use pulldown_cmark::{
    Alignment as PdAlign, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};

use super::ast::{Align, Block, Document, Inline, ListItem};

pub fn parse(src: &str) -> Document {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let events: Vec<Event<'_>> = Parser::new_ext(src, opts).collect();
    let mut c = Cursor { ev: events, i: 0 };
    let blocks = parse_blocks(&mut c, &|_| false);
    Document { blocks }
}

// ---------------------------------------------------------------------------
// Cursor over the collected event stream
// ---------------------------------------------------------------------------

struct Cursor<'a> {
    ev: Vec<Event<'a>>,
    i: usize,
}

impl<'a> Cursor<'a> {
    fn peek(&self) -> Option<&Event<'a>> {
        self.ev.get(self.i)
    }
    fn next(&mut self) -> Option<Event<'a>> {
        let e = self.ev.get(self.i).cloned();
        if e.is_some() {
            self.i += 1;
        }
        e
    }
    #[allow(dead_code)]
    fn done(&self) -> bool {
        self.i >= self.ev.len()
    }
}

// ---------------------------------------------------------------------------
// Blocks
// ---------------------------------------------------------------------------

fn parse_blocks<'a>(c: &mut Cursor<'a>, stop: &dyn Fn(&Event<'a>) -> bool) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();

    while let Some(ev) = c.peek() {
        if stop(ev) {
            break;
        }
        let ev = ev.clone();
        match ev {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {
                    c.next();
                    let inl = parse_inlines(c, &|e| matches!(e, Event::End(TagEnd::Paragraph)));
                    consume_end(c);
                    out.push(Block::Paragraph(trim_inlines(inl)));
                }

                Tag::Heading { level, .. } => {
                    c.next();
                    let inl = parse_inlines(c, &|e| matches!(e, Event::End(TagEnd::Heading(_))));
                    consume_end(c);
                    out.push(Block::Heading {
                        level: heading_level(level),
                        inlines: trim_inlines(inl),
                    });
                }

                Tag::CodeBlock(kind) => {
                    c.next();
                    let lang = match kind {
                        CodeBlockKind::Fenced(l) => {
                            let l = l.trim();
                            if l.is_empty() {
                                None
                            } else {
                                Some(l.to_string())
                            }
                        }
                        CodeBlockKind::Indented => None,
                    };
                    let mut code = String::new();
                    while let Some(e) = c.peek() {
                        match e {
                            Event::End(TagEnd::CodeBlock) => {
                                c.next();
                                break;
                            }
                            Event::Text(t) => {
                                code.push_str(t);
                                c.next();
                            }
                            Event::SoftBreak | Event::HardBreak => {
                                code.push('\n');
                                c.next();
                            }
                            _ => {
                                c.next();
                            }
                        }
                    }
                    out.push(Block::CodeBlock { lang, code });
                }

                Tag::BlockQuote(_) => {
                    c.next();
                    let inner =
                        parse_blocks(c, &|e| matches!(e, Event::End(TagEnd::BlockQuote(_))));
                    consume_end(c);
                    out.push(Block::Quote(inner));
                }

                Tag::List(start) => {
                    c.next();
                    let ordered = start.is_some();
                    let mut items: Vec<ListItem> = Vec::new();
                    while let Some(e) = c.peek() {
                        match e {
                            Event::End(TagEnd::List(_)) => {
                                c.next();
                                break;
                            }
                            Event::Start(Tag::Item) => {
                                c.next();
                                let mut checked = None;
                                if let Some(Event::TaskListMarker(b)) = c.peek() {
                                    checked = Some(*b);
                                    c.next();
                                }
                                let blocks =
                                    parse_blocks(c, &|e| matches!(e, Event::End(TagEnd::Item)));
                                consume_end(c);
                                items.push(ListItem { checked, blocks });
                            }
                            _ => {
                                c.next();
                            }
                        }
                    }
                    out.push(Block::List {
                        ordered,
                        start: start.unwrap_or(1),
                        items,
                    });
                }

                Tag::Table(aligns) => {
                    c.next();
                    let aligns: Vec<Align> = aligns.iter().map(convert_align).collect();
                    let mut head: Vec<Vec<Inline>> = Vec::new();
                    let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();

                    loop {
                        match c.peek() {
                            Some(Event::End(TagEnd::Table)) | None => {
                                c.next();
                                break;
                            }
                            Some(Event::Start(Tag::TableHead)) => {
                                c.next();
                                loop {
                                    match c.peek() {
                                        Some(Event::End(TagEnd::TableHead)) | None => {
                                            c.next();
                                            break;
                                        }
                                        Some(Event::Start(Tag::TableCell)) => {
                                            c.next();
                                            let cell = parse_inlines(
                                                c,
                                                &|e| matches!(e, Event::End(TagEnd::TableCell)),
                                            );
                                            consume_end(c);
                                            head.push(trim_inlines(cell));
                                        }
                                        Some(Event::Start(Tag::TableRow)) => break,
                                        _ => {
                                            c.next();
                                        }
                                    }
                                }
                            }
                            Some(Event::Start(Tag::TableRow)) => {
                                c.next();
                                let mut row: Vec<Vec<Inline>> = Vec::new();
                                loop {
                                    match c.peek() {
                                        Some(Event::End(TagEnd::TableRow)) | None => {
                                            c.next();
                                            break;
                                        }
                                        Some(Event::Start(Tag::TableCell)) => {
                                            c.next();
                                            let cell = parse_inlines(
                                                c,
                                                &|e| matches!(e, Event::End(TagEnd::TableCell)),
                                            );
                                            consume_end(c);
                                            row.push(trim_inlines(cell));
                                        }
                                        _ => {
                                            c.next();
                                        }
                                    }
                                }
                                rows.push(row);
                            }
                            Some(_) => {
                                c.next();
                            }
                        }
                    }
                    out.push(Block::Table { aligns, head, rows });
                }

                Tag::HtmlBlock => {
                    c.next();
                    let mut s = String::new();
                    while let Some(e) = c.peek() {
                        if matches!(e, Event::End(TagEnd::HtmlBlock)) {
                            c.next();
                            break;
                        }
                        if let Event::Text(t) = e {
                            s.push_str(t);
                        }
                        c.next();
                    }
                    out.push(Block::Html(s));
                }

                Tag::FootnoteDefinition(label) => {
                    c.next();
                    let blocks = parse_blocks(
                        c,
                        &|e| matches!(e, Event::End(TagEnd::FootnoteDefinition)),
                    );
                    consume_end(c);
                    out.push(Block::FootnoteDef {
                        label: label.to_string(),
                        blocks,
                    });
                }

                // Definition lists and metadata blocks: keep their textual
                // content but drop the extra structure.
                Tag::DefinitionList => {
                    c.next();
                    let inner =
                        parse_blocks(c, &|e| matches!(e, Event::End(TagEnd::DefinitionList)));
                    consume_end(c);
                    out.extend(inner);
                }
                Tag::DefinitionListTitle => {
                    c.next();
                    let inl = parse_inlines(
                        c,
                        &|e| matches!(e, Event::End(TagEnd::DefinitionListTitle)),
                    );
                    consume_end(c);
                    let inl = trim_inlines(inl);
                    if !inl.is_empty() {
                        out.push(Block::Heading {
                            level: 4,
                            inlines: inl,
                        });
                    }
                }
                Tag::DefinitionListDefinition => {
                    c.next();
                    let inner = parse_blocks(
                        c,
                        &|e| matches!(e, Event::End(TagEnd::DefinitionListDefinition)),
                    );
                    consume_end(c);
                    out.extend(inner);
                }

                Tag::MetadataBlock(_) => {
                    c.next();
                    while let Some(e) = c.peek() {
                        if matches!(e, Event::End(TagEnd::MetadataBlock(_))) {
                            c.next();
                            break;
                        }
                        c.next();
                    }
                }

                // Inline-only tags that somehow appear at block level.
                _ => {
                    c.next();
                    let inl = parse_inlines(
                        c,
                        &|e| matches!(e, Event::Start(_) | Event::Rule | Event::Html(_)),
                    );
                    let inl = trim_inlines(inl);
                    if !inl.is_empty() {
                        out.push(Block::Paragraph(inl));
                    }
                }
            },

            Event::Rule => {
                c.next();
                out.push(Block::Rule);
            }

            Event::Html(s) => {
                c.next();
                out.push(Block::Html(s.to_string()));
            }

            Event::Text(_) | Event::Code(_) | Event::InlineHtml(_) | Event::FootnoteReference(_)
            | Event::SoftBreak | Event::HardBreak | Event::InlineMath(_) | Event::DisplayMath(_)
            | Event::TaskListMarker(_) => {
                let inl = parse_inlines(
                    c,
                    &|e| matches!(e, Event::Start(_) | Event::Rule | Event::Html(_)),
                );
                let inl = trim_inlines(inl);
                if !inl.is_empty() {
                    out.push(Block::Paragraph(inl));
                }
            }

            Event::End(_) => {
                c.next();
            }
        }
    }

    out
}

fn consume_end<'a>(c: &mut Cursor<'a>) {
    if let Some(Event::End(_)) = c.peek() {
        c.next();
    }
}

fn heading_level(l: HeadingLevel) -> u8 {
    match l {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn convert_align(a: &PdAlign) -> Align {
    match a {
        PdAlign::None => Align::None,
        PdAlign::Left => Align::Left,
        PdAlign::Center => Align::Center,
        PdAlign::Right => Align::Right,
    }
}

// ---------------------------------------------------------------------------
// Inlines
// ---------------------------------------------------------------------------

fn parse_inlines<'a>(c: &mut Cursor<'a>, stop: &dyn Fn(&Event<'a>) -> bool) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();

    while let Some(ev) = c.peek() {
        if stop(ev) {
            break;
        }
        let ev = ev.clone();
        match ev {
            Event::Text(t) => {
                c.next();
                out.push(Inline::Text(t.to_string()));
            }
            Event::Code(t) => {
                c.next();
                out.push(Inline::Code(t.to_string()));
            }
            Event::InlineMath(t) | Event::DisplayMath(t) => {
                c.next();
                out.push(Inline::Code(t.to_string()));
            }
            Event::InlineHtml(t) => {
                c.next();
                out.push(Inline::Html(t.to_string()));
            }
            Event::FootnoteReference(l) => {
                c.next();
                out.push(Inline::FootnoteRef(l.to_string()));
            }
            Event::SoftBreak => {
                c.next();
                out.push(Inline::SoftBreak);
            }
            Event::HardBreak => {
                c.next();
                out.push(Inline::HardBreak);
            }
            Event::Html(s) => {
                c.next();
                out.push(Inline::Html(s.to_string()));
            }

            Event::Start(tag) => match tag {
                Tag::Emphasis => {
                    c.next();
                    let kids = parse_inlines(c, &|e| matches!(e, Event::End(TagEnd::Emphasis)));
                    consume_end(c);
                    out.push(Inline::Emph(kids));
                }
                Tag::Strong => {
                    c.next();
                    let kids = parse_inlines(c, &|e| matches!(e, Event::End(TagEnd::Strong)));
                    consume_end(c);
                    out.push(Inline::Strong(kids));
                }
                Tag::Strikethrough => {
                    c.next();
                    let kids =
                        parse_inlines(c, &|e| matches!(e, Event::End(TagEnd::Strikethrough)));
                    consume_end(c);
                    out.push(Inline::Strike(kids));
                }
                Tag::Link {
                    dest_url, title, ..
                } => {
                    c.next();
                    let kids = parse_inlines(c, &|e| matches!(e, Event::End(TagEnd::Link)));
                    consume_end(c);
                    out.push(Inline::Link {
                        dest: dest_url.to_string(),
                        title: title.to_string(),
                        children: kids,
                    });
                }
                Tag::Image {
                    dest_url, title, ..
                } => {
                    c.next();
                    let kids = parse_inlines(c, &|e| matches!(e, Event::End(TagEnd::Image)));
                    consume_end(c);
                    out.push(Inline::Image {
                        dest: dest_url.to_string(),
                        title: title.to_string(),
                        alt: kids,
                    });
                }
                _ => {
                    c.next();
                }
            },

            Event::End(_) | Event::Rule | Event::TaskListMarker(_) => {
                // Block-level events while reading inline content: stop here so
                // the block parser can handle them.
                break;
            }
        }
    }

    out
}

/// Drops leading/trailing whitespace-only text runs.
fn trim_inlines(mut v: Vec<Inline>) -> Vec<Inline> {
    while matches!(v.first(), Some(Inline::Text(t)) if t.trim().is_empty()) {
        v.remove(0);
    }
    while matches!(v.last(), Some(Inline::Text(t)) if t.trim().is_empty()) {
        v.pop();
    }
    v
}
