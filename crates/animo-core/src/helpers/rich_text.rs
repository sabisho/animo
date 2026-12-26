//! Rich HTML / AniList-flavored Markdown sanitizer & paragraph parser.

use std::borrow::Cow;

/// Inline style range inside a parsed [`SynopsisParagraph`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SynopsisSpan {
    pub start: usize,
    pub end: usize,
    pub bold: bool,
    pub italic: bool,
}

/// Single paragraph produced by [`parse_rich_synopsis`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SynopsisParagraph {
    pub text: String,
    pub spans: Vec<SynopsisSpan>,
}

/// Returns `true` for C0/C1 control characters and Unicode bidi override/isolate controls that
/// must never appear in rendered UI text.
#[inline]
pub fn is_forbidden_display_char(c: char) -> bool {
    matches!(
        c,
        '\u{0000}'..='\u{0008}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000E}'..='\u{001F}'
            | '\u{007F}'..='\u{009F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
    )
}

/// Strips C0/C1 control characters and Unicode bidi override/isolate controls from untrusted
/// display text (preserves `\t`, `\n`, `\r`).
pub fn sanitize_display_text(input: &str) -> String {
    if !input.chars().any(is_forbidden_display_char) {
        return input.to_owned();
    }
    input
        .chars()
        .filter(|&c| !is_forbidden_display_char(c))
        .collect()
}

fn decode_html_entity(entity: &str) -> Option<String> {
    match entity {
        "amp" => Some("&".to_owned()),
        "lt" => Some("<".to_owned()),
        "gt" => Some(">".to_owned()),
        "quot" => Some("\"".to_owned()),
        "apos" | "#39" | "#039" => Some("'".to_owned()),
        "nbsp" => Some(" ".to_owned()),
        "ndash" => Some("–".to_owned()),
        "mdash" => Some("—".to_owned()),
        "hellip" => Some("…".to_owned()),
        _ if let Some(hex) = entity.strip_prefix("#x").or_else(|| entity.strip_prefix("#X")) => {
            u32::from_str_radix(hex, 16)
                .ok()
                .and_then(char::from_u32)
                .map(|c| {
                    if is_forbidden_display_char(c) {
                        String::new()
                    } else {
                        c.to_string()
                    }
                })
        }
        _ if let Some(dec) = entity.strip_prefix('#') => dec
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|c| {
                if is_forbidden_display_char(c) {
                    String::new()
                } else {
                    c.to_string()
                }
            }),
        _ => None,
    }
}

/// Preprocesses AniList-flavored Markdown & layout HTML (`img420(...)`, `webm(...)`,
/// `youtube(...)`, `~!...!~`, `**bold**`, `__bold__`, headings, and rule lines) so
/// [`parse_rich_synopsis`] renders clean readable paragraphs with bold/italic spans.
pub fn parse_rich_review(raw: &str) -> Vec<SynopsisParagraph> {
    let is_divider = |text: &str| {
        text.chars().count() >= 3
            && text.chars().all(|ch| {
                ch.is_whitespace()
                    || matches!(
                        ch,
                        '-' | '='
                            | '_'
                            | '~'
                            | '*'
                            | '·'
                            | '•'
                            | '★'
                            | '☆'
                            | '✦'
                            | '✧'
                            | '❖'
                            | '◆'
                            | '◇'
                            | '●'
                            | '○'
                            | '▪'
                            | '▫'
                            | '═'
                            | '─'
                            | '━'
                            | '┄'
                            | '┅'
                            | '┈'
                            | '┉'
                            | '–'
                            | '—'
                            | '―'
                    )
            })
    };

    let mut cleaned = String::with_capacity(raw.len());
    for line in raw.lines() {
        let mut s: Cow<'_, str> = Cow::Borrowed(line.trim());
        if s.is_empty() {
            cleaned.push('\n');
            cleaned.push('\n');
            continue;
        }
        if is_divider(&s) {
            continue;
        }
        // Also strip standalone HTML-wrapped divider lines like `<center>═══★═══</center>`.
        if s.contains('<') {
            let stripped_tags = strip_inline_html_tags(&s);
            if is_divider(&stripped_tags) {
                continue;
            }
        }
        if s.contains('(') {
            s = Cow::Owned(strip_anilist_embed_tokens(&s));
        }
        if s.contains("~!") || s.contains("!~") {
            s = Cow::Owned(s.replace("~!", "").replace("!~", ""));
        }
        let trimmed_start = s.trim_start_matches('#');
        if trimmed_start.len() < s.len() && trimmed_start.starts_with(' ') {
            s = Cow::Owned(format!("<b>{}</b>", trimmed_start.trim()));
        }
        if s.contains("**") {
            s = Cow::Owned(replace_delimited_pair(&s, "**", "<b>", "</b>"));
        }
        if s.contains("__") {
            s = Cow::Owned(replace_delimited_pair(&s, "__", "<b>", "</b>"));
        }
        if s.trim().is_empty() {
            continue;
        }
        cleaned.push_str(&s);
        cleaned.push('\n');
    }
    parse_rich_synopsis(&cleaned)
}

fn strip_inline_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn strip_anilist_embed_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while !rest.is_empty() {
        let mut matched_len = None;
        for prefix in ["img", "webm", "youtube"] {
            if rest.len() >= prefix.len()
                && rest.is_char_boundary(prefix.len())
                && rest[..prefix.len()].eq_ignore_ascii_case(prefix)
            {
                let after_prefix = &rest[prefix.len()..];
                let after_digits =
                    after_prefix.trim_start_matches(|c: char| c.is_ascii_digit() || c == '%');
                if after_digits.starts_with('(')
                    && let Some(close) = after_digits.bytes().take(512).position(|b| b == b')')
                {
                    matched_len = Some(rest.len() - after_digits.len() + close + 1);
                    break;
                }
            }
        }
        if let Some(len) = matched_len {
            rest = &rest[len..];
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        } else {
            break;
        }
    }
    out
}

fn replace_delimited_pair(input: &str, delim: &str, open_tag: &str, close_tag: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    let mut open = false;
    while let Some(pos) = rest.find(delim) {
        out.push_str(&rest[..pos]);
        out.push_str(if open { close_tag } else { open_tag });
        open = !open;
        rest = &rest[pos + delim.len()..];
    }
    out.push_str(rest);
    if open {
        out.push_str(close_tag);
    }
    out
}

/// Parses AniList HTML/entity-formatted synopses (`<br>`, `<p>`, `<b>`, `<strong>`, `<i>`,
/// `<em>`, `&amp;`, `&#39;`, etc.) into clean paragraphs with bold/italic byte ranges.
/// Strips any unknown tags safely so raw HTML never leaks into the UI.
pub fn parse_rich_synopsis(raw: &str) -> Vec<SynopsisParagraph> {
    let mut paragraphs: Vec<SynopsisParagraph> = Vec::new();
    let mut cur_text = String::new();
    let mut cur_spans: Vec<SynopsisSpan> = Vec::new();
    let mut bold_depth: usize = 0;
    let mut italic_depth: usize = 0;
    let mut pending_break = false;

    let flush_para = |text: &mut String, spans: &mut Vec<SynopsisSpan>, out: &mut Vec<SynopsisParagraph>| {
        let trimmed_end = text.trim_end().len();
        text.truncate(trimmed_end);
        let leading = text.len() - text.trim_start().len();
        if leading > 0 {
            text.drain(..leading);
            for s in spans.iter_mut() {
                s.start = s.start.saturating_sub(leading);
                s.end = s.end.saturating_sub(leading);
            }
        }
        spans.retain(|s| {
            let max = text.len();
            s.start < max && s.end > s.start
        });
        for s in spans.iter_mut() {
            s.end = s.end.min(text.len());
        }
        if !text.is_empty() {
            out.push(SynopsisParagraph {
                text: std::mem::take(text),
                spans: std::mem::take(spans),
            });
        } else {
            text.clear();
            spans.clear();
        }
    };

    let push_str = |chunk: &str,
                    bold: bool,
                    italic: bool,
                    text: &mut String,
                    spans: &mut Vec<SynopsisSpan>| {
        if chunk.is_empty() {
            return;
        }
        let start = text.len();
        text.push_str(chunk);
        let end = text.len();
        if bold || italic {
            if let Some(last) = spans.last_mut()
                && last.end == start
                && last.bold == bold
                && last.italic == italic
            {
                last.end = end;
            } else {
                spans.push(SynopsisSpan {
                    start,
                    end,
                    bold,
                    italic,
                });
            }
        }
    };

    let bytes = raw.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch_slice = &raw[i..];
        if ch_slice.starts_with('<') {
            if let Some(rel_end) = ch_slice.bytes().take(128).position(|b| b == b'>') {
            let tag_inner = ch_slice[1..rel_end].trim();
            let lower = tag_inner
                .trim_end_matches('/')
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            match lower.as_str() {
                "br" => {
                    if pending_break {
                        flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
                        pending_break = false;
                    } else if !cur_text.trim().is_empty() {
                        pending_break = true;
                    }
                }
                "p" | "/p" | "div" | "/div" | "hr" | "h1" | "/h1" | "h2" | "/h2" | "h3" | "/h3"
                | "h4" | "/h4" | "h5" | "/h5" | "h6" | "/h6" | "center" | "/center" | "li"
                | "/li" => {
                    if lower == "li" {
                        push_str(
                            "• ",
                            bold_depth > 0,
                            italic_depth > 0,
                            &mut cur_text,
                            &mut cur_spans,
                        );
                    } else {
                        flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
                        pending_break = false;
                    }
                }
                "b" | "strong" => bold_depth += 1,
                "/b" | "/strong" => bold_depth = bold_depth.saturating_sub(1),
                "i" | "em" => italic_depth += 1,
                "/i" | "/em" => italic_depth = italic_depth.saturating_sub(1),
                _ => {}
            }
            i += rel_end + 1;
            continue;
            }
            i += 1;
            continue;
        }
        if ch_slice.starts_with('&')
            && let Some(rel_semi) = ch_slice.find(';')
            && rel_semi <= 12
        {
            let entity = &ch_slice[1..rel_semi];
            if let Some(decoded) = decode_html_entity(entity) {
                if pending_break && !decoded.trim().is_empty() {
                    cur_text.push('\n');
                    pending_break = false;
                }
                push_str(
                    &decoded,
                    bold_depth > 0,
                    italic_depth > 0,
                    &mut cur_text,
                    &mut cur_spans,
                );
                i += rel_semi + 1;
                continue;
            }
        }
        let Some(ch) = ch_slice.chars().next() else {
            break;
        };
        if ch == '\r' || is_forbidden_display_char(ch) {
            i += ch.len_utf8();
            continue;
        }
        if ch == '\n' {
            if pending_break {
                flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
                pending_break = false;
            } else if !cur_text.trim().is_empty() {
                pending_break = true;
            }
            i += ch.len_utf8();
            continue;
        }
        if pending_break && !ch.is_whitespace() {
            cur_text.push('\n');
            pending_break = false;
        }
        // Batch contiguous plain-text runs instead of pushing one char at a time.
        let run_start = i;
        i += ch.len_utf8();
        while i < bytes.len() {
            let b = bytes[i];
            if b == b'<' || b == b'&' || b == b'\r' || b == b'\n' || b < 0x20 || b == 0x7F {
                break;
            }
            if b < 0x80 {
                i += 1;
            } else {
                let Some(next_ch) = raw[i..].chars().next() else {
                    break;
                };
                if is_forbidden_display_char(next_ch) {
                    break;
                }
                i += next_ch.len_utf8();
            }
        }
        push_str(
            &raw[run_start..i],
            bold_depth > 0,
            italic_depth > 0,
            &mut cur_text,
            &mut cur_spans,
        );
    }
    flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
    paragraphs
}

