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

    // `into_offset_iter` also yields the byte range of every event, which is
    // what lets a toggled task list checkbox be written back into the file.
    let events: Vec<(Event<'_>, std::ops::Range<usize>)> =
        Parser::new_ext(src, opts).into_offset_iter().collect();
    let mut c = Cursor { ev: events, i: 0 };
    let blocks = parse_blocks(&mut c, &|_| false);
    Document { blocks }
}

/// Returns `src` with the task list marker of the item starting at `start`
/// flipped (`[ ]` <-> `[x]`).
///
/// `start` is the byte offset the parser reported for that list item. The
/// marker sits right after the bullet, so only a short window is searched —
/// that keeps a nested or following item from stealing the toggle. Returns
/// `None` when there is no marker to flip (a plain list item).
pub fn flip_task_marker(src: &str, start: usize) -> Option<String> {
    let tail = src.get(start..)?;
    let open = tail.find("[ ]");
    let done = tail.find("[x]");
    let at = match (open, done) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => return None,
    };
    // Far enough out and it belongs to a different item, not this one.
    if at > 200 {
        return None;
    }
    let replacement = if open == Some(at) { "[x]" } else { "[ ]" };
    let mut out = src.to_string();
    out.replace_range(start + at..start + at + 3, replacement);
    Some(out)
}

// ---------------------------------------------------------------------------
// Cursor over the collected event stream
// ---------------------------------------------------------------------------

struct Cursor<'a> {
    ev: Vec<(Event<'a>, std::ops::Range<usize>)>,
    i: usize,
}

impl<'a> Cursor<'a> {
    fn peek(&self) -> Option<&Event<'a>> {
        self.ev.get(self.i).map(|(e, _)| e)
    }
    fn next(&mut self) -> Option<Event<'a>> {
        let e = self.ev.get(self.i).map(|(e, _)| e.clone());
        if e.is_some() {
            self.i += 1;
        }
        e
    }
    /// Byte range of the event that comes next — used to locate a task list
    /// item in the source so a toggled checkbox can be written back.
    fn range(&self) -> std::ops::Range<usize> {
        self.ev
            .get(self.i)
            .map(|(_, r)| r.clone())
            .unwrap_or(0..0)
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
                                let start = c.range().start;
                                c.next();
                                let mut checked = None;
                                if let Some(Event::TaskListMarker(b)) = c.peek() {
                                    checked = Some(*b);
                                    c.next();
                                }
                                let blocks =
                                    parse_blocks(c, &|e| matches!(e, Event::End(TagEnd::Item)));
                                consume_end(c);
                                items.push(ListItem {
                                    checked,
                                    blocks,
                                    start,
                                });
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

#[cfg(test)]
mod tests {
    use super::*;

    /// `(source offset, checked state)` of every list item in `src`.
    fn items(src: &str) -> Vec<(usize, Option<bool>)> {
        parse(src)
            .blocks
            .iter()
            .filter_map(|b| match b {
                Block::List { items, .. } => Some(items),
                _ => None,
            })
            .flatten()
            .map(|i| (i.start, i.checked))
            .collect()
    }

    #[test]
    fn flips_unchecked_to_checked() {
        let src = "- [ ] offen\n";
        let out = flip_task_marker(src, 0).expect("marker");
        assert_eq!(out, "- [x] offen\n");
        assert_eq!(items(&out)[0].1, Some(true));
    }

    #[test]
    fn flips_checked_to_unchecked() {
        let src = "- [x] erledigt\n";
        let out = flip_task_marker(src, 0).expect("marker");
        assert_eq!(out, "- [ ] erledigt\n");
        assert_eq!(items(&out)[0].1, Some(false));
    }

    #[test]
    fn toggles_each_item_independently() {
        let src = "- [ ] eins\n- [x] zwei\n- [ ] drei\n";
        let before = items(src);
        assert_eq!(before.len(), 3);

        for (i, (start, _)) in before.iter().enumerate() {
            let out = flip_task_marker(src, *start).expect("marker");
            let after = items(&out);
            for (j, (_, state)) in after.iter().enumerate() {
                let expected = if i == j {
                    Some(!before[i].1.expect("task item"))
                } else {
                    before[j].1
                };
                assert_eq!(*state, expected, "item {j} after toggling {i}");
            }
        }
    }

    #[test]
    fn plain_list_item_has_no_marker() {
        let src = "- normaler Eintrag\n";
        let (start, checked) = items(src)[0];
        assert_eq!(checked, None);
        assert!(flip_task_marker(src, start).is_none());
    }

    #[test]
    fn works_after_non_ascii_text() {
        // Byte offsets, not char offsets: the heading must not shift the marker.
        let src = "# Überschrift äöüß\n\n- [ ] aufgabe\n";
        let (start, _) = items(src)[0];
        let out = flip_task_marker(src, start).expect("marker");
        assert!(out.contains("- [x] aufgabe"));
        assert_eq!(items(&out)[0].1, Some(true));
        // Source is unchanged apart from the marker.
        assert_eq!(out.replace("[x]", "[ ]"), src);
    }

    #[test]
    fn toggling_twice_restores_the_source() {
        let src = "- [ ] a\n- [x] b\n";
        let once = flip_task_marker(src, items(src)[0].0).expect("marker");
        let twice = flip_task_marker(&once, items(&once)[0].0).expect("marker");
        assert_eq!(twice, src);
    }
}
