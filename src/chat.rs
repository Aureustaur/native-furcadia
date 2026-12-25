//! Furcadia rich chat markup parser and plain-text / ANSI renderers.
//!
//! Furcadia sends chat lines prefixed with `(` containing an HTML-like subset:
//! `<font color='...'>`, `<b>`, `<i>`, `<u>`, `<a href='...'>`, `<name shortname='...'>`,
//! `<img src='fsh://system.fsh:N' ...>` (smileys/desctags), and `<br>`.
//! [`parse_chat_line`] converts raw server lines into a styled [`ChatLine`] with
//! auto-linked URLs and decoded HTML entities, preserving an explicit style stack.

/// Active formatting state for a text span in a Furcadia chat line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatStyle {
    pub color: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub link: Option<String>,
}

/// A single rendered segment inside a `ChatLine`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatSpan {
    Text {
        text: String,
        style: ChatStyle,
    },
    Image {
        src: String,
        alt: Option<String>,
    },
}

/// Structured representation of a `(`-prefixed Furcadia chat/system message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatLine {
    pub channel: Option<String>,
    pub spans: Vec<ChatSpan>,
}

impl ChatLine {
    /// Returns the plain-text representation of the chat line (using `alt` text for inline icons if non-empty).
    pub fn to_plain_text(&self) -> String {
        let mut out = String::new();
        for span in &self.spans {
            match span {
                ChatSpan::Text { text, .. } => out.push_str(text),
                ChatSpan::Image { alt: Some(alt), .. } if !alt.is_empty() => {
                    out.push('[');
                    out.push_str(alt);
                    out.push(']');
                }
                ChatSpan::Image { .. } => {}
            }
        }
        out
    }

    /// Returns an ANSI-colored terminal representation of the chat line.
    pub fn to_ansi(&self) -> String {
        let mut out = String::new();
        for span in &self.spans {
            match span {
                ChatSpan::Image { alt: Some(alt), .. } if !alt.is_empty() => {
                    out.push_str("\x1b[2m[");
                    out.push_str(alt);
                    out.push_str("]\x1b[0m");
                }
                ChatSpan::Image { .. } => {}
                ChatSpan::Text { text, style } => {
                    let mut codes: Vec<&str> = Vec::new();
                    if style.bold {
                        codes.push("1");
                    }
                    if style.italic {
                        codes.push("3");
                    }
                    if style.underline || style.link.is_some() {
                        codes.push("4");
                    }
                    if let Some(color) = style.color.as_deref() {
                        if let Some(ansi) = map_color_to_ansi(color) {
                            codes.push(ansi);
                        }
                    } else if style.link.is_some() {
                        codes.push("36");
                    }

                    if codes.is_empty() {
                        out.push_str(text);
                    } else {
                        out.push_str("\x1b[");
                        out.push_str(&codes.join(";"));
                        out.push('m');
                        out.push_str(text);
                        out.push_str("\x1b[0m");
                    }
                }
            }
        }
        out
    }
}

fn map_color_to_ansi(color: &str) -> Option<&'static str> {
    match color.to_ascii_lowercase().as_str() {
        "success" | "green" => Some("32"),
        "warning" | "yellow" | "orange" => Some("33"),
        "error" | "danger" | "red" => Some("31"),
        "whisper" | "purple" | "magenta" | "trade" => Some("35"),
        "emit" | "bcast" | "broadcast" | "cyan" | "link" | "furclink" | "dragonspeak" => Some("36"),
        "shout" | "blue" | "notify" | "highlight" | "query" => Some("34"),
        "emote" => Some("3;35"),
        _ => None,
    }
}

/// Parses a Furcadia `(` chat payload (without the leading `(`) into a `ChatLine`.
pub fn parse_chat_line(input: &str) -> ChatLine {
    let mut channel = None;
    let mut spans = Vec::new();
    let mut style_stack: Vec<ChatStyle> = vec![ChatStyle::default()];
    let mut in_name_tag = 0usize;
    let mut rest = input;

    while !rest.is_empty() {
        if let Some(lt) = rest.find('<') {
            if lt > 0 {
                let decoded = unescape_html(&rest[..lt]);
                let clean = clean_furcadia_text(&decoded, in_name_tag > 0);
                push_text(&mut spans, &clean, style_stack.last().unwrap());
            }
            let after_lt = &rest[lt + 1..];
            if let Some(gt) = after_lt.find('>') {
                let raw_tag = &after_lt[..gt];
                if is_plausible_html_tag(raw_tag) {
                    rest = &after_lt[gt + 1..];
                    handle_tag(
                        raw_tag.trim(),
                        &mut channel,
                        &mut spans,
                        &mut style_stack,
                        &mut in_name_tag,
                    );
                    continue;
                }
            }
            push_text(&mut spans, "<", style_stack.last().unwrap());
            rest = after_lt;
        } else {
            let decoded = unescape_html(rest);
            let clean = clean_furcadia_text(&decoded, in_name_tag > 0);
            push_text(&mut spans, &clean, style_stack.last().unwrap());
            break;
        }
    }

    ChatLine { channel, spans }
}

/// Rewrites Furcadia's own-speech echo (`<font color='myspeech'>You say, "..."</font>`)
/// to `<Character Name>: ...` with a clickable `name://` speaker link while preserving
/// inline formatting, links, images, and `myspeech` styling.
///
/// Returns `None` if `character_name` is empty/`"Unknown"` or if `line` does not match
/// the exact `myspeech` `You say, "..."` wrapper.
pub fn rewrite_you_say_line(line: &ChatLine, character_name: &str) -> Option<ChatLine> {
    let display_name = character_name.trim().replace('|', " ");
    if display_name.is_empty() || display_name.eq_ignore_ascii_case("Unknown") {
        return None;
    }

    let first_style = match line.spans.first()? {
        ChatSpan::Text { text, style }
            if style.link.is_none()
                && style
                    .color
                    .as_deref()
                    .is_some_and(|c| c.eq_ignore_ascii_case("myspeech"))
                && text.starts_with("You say, \"") =>
        {
            style.clone()
        }
        _ => return None,
    };

    let mut body_spans = line.spans.clone();
    if let Some(ChatSpan::Text { text, .. }) = body_spans.first_mut() {
        *text = text.strip_prefix("You say, \"")?.to_owned();
    }

    match body_spans.last_mut()? {
        ChatSpan::Text { text, style }
            if style.link.is_none()
                && style
                    .color
                    .as_deref()
                    .is_some_and(|c| c.eq_ignore_ascii_case("myspeech")) =>
        {
            *text = text.strip_suffix('"')?.to_owned();
        }
        _ => return None,
    }

    let short_name = display_name.replace(' ', "|");
    let name_style = ChatStyle {
        link: Some(format!("name://{short_name}")),
        ..first_style.clone()
    };

    let mut spans = Vec::with_capacity(body_spans.len() + 2);
    spans.push(ChatSpan::Text {
        text: display_name,
        style: name_style,
    });
    spans.push(ChatSpan::Text {
        text: ": ".to_owned(),
        style: first_style,
    });

    for span in body_spans {
        match span {
            ChatSpan::Text { text, style } => {
                if text.is_empty() {
                    continue;
                }
                if let Some(ChatSpan::Text {
                    text: prev,
                    style: prev_style,
                }) = spans.last_mut()
                {
                    if prev_style == &style {
                        prev.push_str(&text);
                        continue;
                    }
                }
                spans.push(ChatSpan::Text { text, style });
            }
            ChatSpan::Image { .. } => spans.push(span),
        }
    }

    Some(ChatLine {
        channel: line.channel.clone(),
        spans,
    })
}

/// Returns `true` only when the slice between `<` and `>` looks like an actual
/// HTML/Furcadia markup tag (e.g. `font color='whisper'`, `/name`, `br/`), so
/// literal `<` characters in chat (like `>.<`, `<3`, or `a < b`) do not swallow
/// subsequent text or real tags such as `<name ...>`.
fn is_plausible_html_tag(raw: &str) -> bool {
    if raw.is_empty() || raw.contains('<') {
        return false;
    }
    let body = raw.strip_prefix('/').unwrap_or(raw);
    let mut chars = body.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() {
        return false;
    }
    for ch in chars {
        if ch.is_ascii_whitespace() || ch == '/' {
            break;
        }
        if !(ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':')) {
            return false;
        }
    }
    true
}

fn push_text(spans: &mut Vec<ChatSpan>, text: &str, style: &ChatStyle) {
    if text.is_empty() {
        return;
    }
    if style.link.is_none() {
        let mut cursor = 0usize;
        let mut search = 0usize;
        while search < text.len() {
            let Some((start, prefix_len)) = find_plain_url(&text[search..]) else {
                break;
            };
            let start = search + start;
            let url_start = start;
            let mut end = url_start + prefix_len;
            while end < text.len() {
                let ch = text[end..].chars().next().unwrap();
                if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\'') {
                    break;
                }
                end += ch.len_utf8();
            }
            let mut url_end = end;
            while url_end > url_start {
                let ch = text[..url_end].chars().next_back().unwrap();
                if matches!(ch, '.' | ',' | '!' | '?' | ';' | ':' | ')' | ']' | '}') {
                    url_end -= ch.len_utf8();
                } else {
                    break;
                }
            }
            if url_end == url_start {
                search = end.max(url_start + prefix_len);
                continue;
            }
            push_plain_text(spans, &text[cursor..url_start], style);
            let url = &text[url_start..url_end];
            let mut link_style = style.clone();
            link_style.link = Some(url.to_owned());
            push_plain_text(spans, url, &link_style);
            cursor = url_end;
            search = url_end;
        }
        if cursor == 0 {
            push_plain_text(spans, text, style);
        } else {
            push_plain_text(spans, &text[cursor..], style);
        }
        return;
    }
    push_plain_text(spans, text, style);
}

fn find_plain_url(text: &str) -> Option<(usize, usize)> {
    for (idx, _) in text.char_indices() {
        let prefix_len = if text[idx..]
            .get(..7)
            .is_some_and(|p| p.eq_ignore_ascii_case("furc://"))
        {
            7
        } else if text[idx..].get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://")) {
            8
        } else if text[idx..].get(..7).is_some_and(|p| p.eq_ignore_ascii_case("http://")) {
            7
        } else {
            continue;
        };
        let boundary_ok = idx == 0
            || !text[..idx]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '@');
        if boundary_ok {
            return Some((idx, prefix_len));
        }
    }
    None
}

fn push_plain_text(spans: &mut Vec<ChatSpan>, text: &str, style: &ChatStyle) {
    if text.is_empty() {
        return;
    }
    if let Some(ChatSpan::Text {
        text: prev,
        style: prev_style,
    }) = spans.last_mut()
    {
        if prev_style == style {
            prev.push_str(text);
            return;
        }
    }
    spans.push(ChatSpan::Text {
        text: text.to_owned(),
        style: style.clone(),
    });
}

fn handle_tag(
    raw_tag: &str,
    channel: &mut Option<String>,
    spans: &mut Vec<ChatSpan>,
    style_stack: &mut Vec<ChatStyle>,
    in_name_tag: &mut usize,
) {
    if raw_tag.is_empty() {
        return;
    }
    let self_closing = raw_tag.ends_with('/');
    let tag_body = raw_tag.trim_end_matches('/').trim();

    if let Some(closing) = tag_body.strip_prefix('/') {
        let name = closing.trim().to_ascii_lowercase();
        if name == "name" {
            *in_name_tag = in_name_tag.saturating_sub(1);
            if style_stack.len() > 1 {
                style_stack.pop();
            }
        } else if matches!(name.as_str(), "font" | "b" | "i" | "u" | "a" | "em" | "strong")
            && style_stack.len() > 1
        {
            style_stack.pop();
        }
        return;
    }

    let tag_name = tag_body
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    match tag_name.as_str() {
        "name" if !self_closing => {
            *in_name_tag += 1;
            let shortname = extract_attr_ci(tag_body, "shortname").unwrap_or_default();
            let mut next = style_stack.last().unwrap().clone();
            next.link = Some(format!("name://{shortname}"));
            if next.color.is_none() {
                next.color = Some("name".to_owned());
            }
            style_stack.push(next);
        }
        "channel" => {
            if let Some(name) = extract_attr_ci(tag_body, "name") {
                *channel = Some(name);
            }
        }
        "img" => {
            if let Some(src) = extract_attr_ci(tag_body, "src") {
                let alt = extract_attr_ci(tag_body, "alt");
                spans.push(ChatSpan::Image { src, alt });
            }
        }
        "font" if !self_closing => {
            let mut next = style_stack.last().unwrap().clone();
            if let Some(color) = extract_attr_ci(tag_body, "color") {
                if color.eq_ignore_ascii_case("emote") {
                    next.italic = true;
                }
                next.color = Some(color);
            }
            style_stack.push(next);
        }
        "b" | "strong" if !self_closing => {
            let mut next = style_stack.last().unwrap().clone();
            next.bold = true;
            style_stack.push(next);
        }
        "i" | "em" if !self_closing => {
            let mut next = style_stack.last().unwrap().clone();
            next.italic = true;
            style_stack.push(next);
        }
        "u" if !self_closing => {
            let mut next = style_stack.last().unwrap().clone();
            next.underline = true;
            style_stack.push(next);
        }
        "a" if !self_closing => {
            let mut next = style_stack.last().unwrap().clone();
            next.link = extract_attr_ci(tag_body, "href");
            style_stack.push(next);
        }
        "br" => {
            push_text(spans, "\n", style_stack.last().unwrap());
        }
        _ => {}
    }
}

fn extract_attr_ci(tag: &str, attr: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let attr_bytes = attr.as_bytes();
    if attr_bytes.is_empty() || bytes.len() < attr_bytes.len() + 1 {
        return None;
    }
    let mut i = 0usize;
    while i + attr_bytes.len() <= bytes.len() {
        let boundary_ok = i == 0 || bytes[i - 1].is_ascii_whitespace();
        if boundary_ok && bytes[i..i + attr_bytes.len()].eq_ignore_ascii_case(attr_bytes) {
            let mut j = i + attr_bytes.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j >= bytes.len() {
                    return None;
                }
                let value = if bytes[j] == b'\'' || bytes[j] == b'"' {
                    let quote = bytes[j];
                    let val_start = j + 1;
                    let rel_end = bytes[val_start..].iter().position(|&b| b == quote)?;
                    &tag[val_start..val_start + rel_end]
                } else {
                    let val_start = j;
                    let rel_end = bytes[val_start..]
                        .iter()
                        .position(|&b| b.is_ascii_whitespace() || b == b'>')
                        .unwrap_or(bytes.len() - val_start);
                    &tag[val_start..val_start + rel_end]
                };
                return Some(unescape_html(value));
            }
        }
        i += 1;
    }
    None
}

/// Parsed Furcadia whisper wrapper line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedWhisper {
    /// True for `[ You whisper "body" to Target . ]` (our own outgoing echo).
    pub outgoing: bool,
    /// Whisper partner: the target for outgoing echoes, the sender for incoming whispers.
    pub peer: String,
    /// Message text without quotes, brackets, or the `to you` suffix.
    pub body: String,
}

/// Parses a plain-text Furcadia whisper wrapper line.
///
/// Outgoing: `[ You whisper "body" to Target . ]`
/// Incoming: `[ Peer whispers, "body" to you. ]` (some emotes lack `to you`)
///
/// The wrapper shapes are checked directly, so message text like ` whispers,`
/// or ` to ` cannot move the peer name or cut the body.
pub fn parse_whisper_line(plain: &str) -> Option<ParsedWhisper> {
    parse_whisper_line_with_range(plain).map(|(whisper, _)| whisper)
}

/// Same as [`parse_whisper_line`], also returning the exact UTF-8 byte range of
/// the raw message body inside `plain`.
pub fn parse_whisper_line_with_range(
    plain: &str,
) -> Option<(ParsedWhisper, std::ops::Range<usize>)> {
    let s = plain.trim();
    let unbracketed = s.trim_start_matches('[').trim_end_matches(']').trim();
    if let Some(rest) = unbracketed.strip_prefix("You whisper ") {
        let quoted = rest.trim_start().strip_prefix('"')?;
        let (body, target) = quoted.rsplit_once("\" to ")?;
        let peer = target.trim().trim_end_matches('.').trim().replace('|', " ");
        if peer.is_empty() || peer.contains('"') {
            return None;
        }
        let start = body.as_ptr() as usize - plain.as_ptr() as usize;
        return Some((
            ParsedWhisper {
                outgoing: true,
                peer,
                body: body.to_owned(),
            },
            start..start + body.len(),
        ));
    }
    let inner = s.strip_prefix('[')?.strip_suffix(']')?.trim();
    let (peer, after) = inner.split_once(" whispers,")?;
    let peer = peer.trim().replace('|', " ");
    if peer.is_empty() || peer.contains(['"', ',', '[', ']', ':']) {
        return None;
    }
    let rest = after.trim().strip_prefix('"')?;
    let body = if let Some(without_suffix) = rest
        .strip_suffix("to you.")
        .or_else(|| rest.strip_suffix("to you"))
    {
        without_suffix.trim_end().strip_suffix('"')?
    } else {
        // Some emote whispers arrive without Furcadia's usual `to you` suffix.
        &rest[..rest.rfind('"')?]
    };
    let start = body.as_ptr() as usize - plain.as_ptr() as usize;
    Some((
        ParsedWhisper {
            outgoing: false,
            peer,
            body: body.to_owned(),
        },
        start..start + body.len(),
    ))
}

fn clean_furcadia_text(text: &str, in_name_tag: bool) -> String {
    if in_name_tag
        || text.starts_with("(You see ")
        || text.starts_with("You see ")
        || (text.starts_with("> ") && text.contains('|'))
    {
        return text.replace('|', " ");
    }
    if let Some(idx) = text.find(" whispers,") {
        let speaker = text[..idx].trim_start().trim_start_matches('[').trim();
        let speaker_like = !speaker.is_empty()
            && speaker.chars().all(|ch| {
                ch.is_alphanumeric() || matches!(ch, ' ' | '|' | '\'' | '-' | '_' | '.')
            });
        if speaker_like {
            let mut out = text[..idx].replace('|', " ");
            out.push_str(&text[idx..]);
            return out;
        }
    }
    text.to_owned()
}

/// Decodes common HTML character references and numeric entities (`&#...;`, `&#x...;`).
pub fn unescape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after_amp = &rest[amp..];
        if let Some(semi) = after_amp[1..].find(';').filter(|&len| len <= 10) {
            let entity = &after_amp[1..1 + semi];
            let replacement = match entity {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "amp" => Some('&'),
                "nbsp" => Some(' '),
                "euro" => Some('€'),
                "trade" => Some('™'),
                "middot" | "sblt" => Some('·'),
                "bblt" => Some('•'),
                "copy" => Some('©'),
                "reg" => Some('®'),
                "deg" => Some('°'),
                "laquo" => Some('«'),
                "raquo" => Some('»'),
                "times" => Some('×'),
                "divide" => Some('÷'),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => entity[1..]
                    .parse::<u32>()
                    .ok()
                    .and_then(char::from_u32),
                _ => None,
            };
            if let Some(ch) = replacement {
                out.push(ch);
                rest = &after_amp[2 + semi..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[amp + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_live_event_channel_line() {
        let raw = "<font color='success'><img src='fsh://system.fsh:83' alt='@events' /><channel name='@events' /> Event channel on.</font>";
        let parsed = parse_chat_line(raw);
        assert_eq!(parsed.channel.as_deref(), Some("@events"));
        assert_eq!(parsed.to_plain_text(), "[@events] Event channel on.");
    }

    #[test]
    fn parse_warning_with_bold_italic_and_link() {
        let raw = "<font color='warning'>Warning: <B>13</B> days, type <I>setemail &lt;email&gt;</I>. <A HREF='http://www.furcadia.com/email.html'>Click here</A></font>";
        let parsed = parse_chat_line(raw);
        assert_eq!(
            parsed.to_plain_text(),
            "Warning: 13 days, type setemail <email>. Click here"
        );
        assert!(parsed.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style } if text == "Click here" && style.link.as_deref() == Some("http://www.furcadia.com/email.html")
        )));
    }

    #[test]
    fn auto_links_plain_furc_dream_urls_and_keeps_trailing_punctuation_out() {
        let parsed = parse_chat_line("Join furc://thedragonstongue, then furc://example/");
        let links: Vec<_> = parsed
            .spans
            .iter()
            .filter_map(|span| match span {
                ChatSpan::Text { text, style } => {
                    style.link.as_deref().map(|url| (text.as_str(), url))
                }
                ChatSpan::Image { .. } => None,
            })
            .collect();
        assert_eq!(
            links,
            vec![
                ("furc://thedragonstongue", "furc://thedragonstongue"),
                ("furc://example/", "furc://example/")
            ]
        );
        assert_eq!(
            parsed.to_plain_text(),
            "Join furc://thedragonstongue, then furc://example/"
        );
    }

    #[test]
    fn parse_emote_name_pipes_and_entities() {
        let raw = "<font color='emote'><name shortname='riza|lightning'>Riza|Lightning</name> waves&#33; &#x27;hi&#x27;</font>";
        let parsed = parse_chat_line(raw);
        assert_eq!(parsed.to_plain_text(), "Riza Lightning waves! 'hi'");
        assert!(parsed.spans.iter().all(|s| matches!(
            s,
            ChatSpan::Text { style, .. } if style.italic && style.color.as_deref() == Some("emote")
        )));
        assert!(parsed.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style }
                if text == "Riza Lightning" && style.link.as_deref() == Some("name://riza|lightning")
        )));

        let raw_name = "<name shortname='aleri'>Alerius</name>: Hello!";
        let parsed_name = parse_chat_line(raw_name);
        assert!(parsed_name.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style }
                if text == "Alerius"
                    && style.link.as_deref() == Some("name://aleri")
                    && style.color.as_deref() == Some("name")
        )));

        let see = parse_chat_line("(You see Riza|Lightning.)");
        assert_eq!(see.to_plain_text(), "(You see Riza Lightning.)");

        let no_double = parse_chat_line("&amp;#39;");
        assert_eq!(no_double.to_plain_text(), "&#39;");
    }

    #[test]
    fn parse_whisper_line_ignores_body_text_and_speech_lookalikes() {
        let outgoing = parse_whisper_line(
            r#"[ You whisper "Aureus K'Tharr smiles and whispers, 'stay close' to him." to Moridin . ]"#,
        )
        .unwrap();
        assert!(outgoing.outgoing);
        assert_eq!(outgoing.peer, "Moridin");
        assert_eq!(
            outgoing.body,
            "Aureus K'Tharr smiles and whispers, 'stay close' to him."
        );

        let quoted =
            parse_whisper_line(r#"[ You whisper "She said "go to him" to me." to Moridin . ]"#)
                .unwrap();
        assert_eq!(quoted.peer, "Moridin");
        assert_eq!(quoted.body, r#"She said "go to him" to me."#);

        let incoming = parse_whisper_line(
            r#"[ Alty|Bunnie whispers, "I said to you: hello." to you. ]"#,
        )
        .unwrap();
        assert!(!incoming.outgoing);
        assert_eq!(incoming.peer, "Alty Bunnie");
        assert_eq!(incoming.body, "I said to you: hello.");

        let no_suffix = parse_whisper_line(r#"[ Alty|Bunnie whispers, ":smiles." ]"#).unwrap();
        assert_eq!(no_suffix.peer, "Alty Bunnie");
        assert_eq!(no_suffix.body, ":smiles.");

        assert!(parse_whisper_line(
            r#"[ Aureus K'Tharr says, 'Alice whispers, "hi" to you.' ]"#
        )
        .is_none());
        assert!(
            parse_whisper_line(r#"Aureus K'Tharr says, 'Alice whispers, "hi" to you.'"#).is_none()
        );
    }

    #[test]
    fn speech_mentioning_whispers_keeps_pipe_separators() {
        let raw = "<font color='myspeech'><name shortname='aureus'>Aureus|K'Tharr</name> says, 'Bob|Smith whispers, hi to you.'</font>";
        let parsed = parse_chat_line(raw);
        assert_eq!(
            parsed.to_plain_text(),
            "Aureus K'Tharr says, 'Bob|Smith whispers, hi to you.'"
        );
    }

    #[test]
    fn parse_whisper_with_literal_less_than_preserves_name_tag() {
        let raw = "<font color='whisper'>[ You whisper \"oops >.<\" to <name shortname='harryhardacre'>Harry|Hardacre</name>. ]</font>";
        let parsed = parse_chat_line(raw);
        assert_eq!(
            parsed.to_plain_text(),
            "[ You whisper \"oops >.<\" to Harry Hardacre. ]"
        );
        assert!(parsed.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style }
                if text == "Harry Hardacre" && style.link.as_deref() == Some("name://harryhardacre")
        )));

        let incoming = "<font color='whisper'>[ <name shortname='harryhardacre'>Harry|Hardacre</name> whispers, \"a < b and <3 and >.<\" to you. ]</font>";
        let parsed_in = parse_chat_line(incoming);
        assert_eq!(
            parsed_in.to_plain_text(),
            "[ Harry Hardacre whispers, \"a < b and <3 and >.<\" to you. ]"
        );

        let unclosed_alpha = "<font color='whisper'>[ You whisper \"hi <foo\" to <name shortname='bob'>Bob</name>. ]</font>";
        let parsed_alpha = parse_chat_line(unclosed_alpha);
        assert_eq!(
            parsed_alpha.to_plain_text(),
            "[ You whisper \"hi <foo\" to Bob. ]"
        );
    }

    #[test]
    fn extract_attr_ci_handles_quotes_spaces_unquoted_and_boundaries() {
        let cases = [
            (
                r#"<a href="https://example.com/a">double</a>"#,
                Some("https://example.com/a"),
            ),
            (
                "<a href='https://example.com/b'>single</a>",
                Some("https://example.com/b"),
            ),
            (
                r#"<A HREF = "https://example.com/c">spaced</A>"#,
                Some("https://example.com/c"),
            ),
            (
                "<a href=https://example.com/d>unquoted</a>",
                Some("https://example.com/d"),
            ),
            (
                r#"<a data-href="https://evil.example" href="https://good.example">ok</a>"#,
                Some("https://good.example"),
            ),
            (r#"<a data-href="https://ignored.example">nope</a>"#, None),
        ];
        for (raw, expected) in cases {
            let parsed = parse_chat_line(raw);
            let got = parsed.spans.iter().find_map(|s| match s {
                ChatSpan::Text { style, .. } => style.link.as_deref(),
                ChatSpan::Image { .. } => None,
            });
            assert_eq!(got, expected, "input: {raw}");
        }
    }

    #[test]
    fn parse_whisper_line_with_range_tracks_exact_body_bytes() {
        let outgoing = r#"[ You whisper "café ☕ check this" to Moridin . ]"#;
        let (parsed, range) = parse_whisper_line_with_range(outgoing).unwrap();
        assert!(parsed.outgoing);
        assert_eq!(&outgoing[range], parsed.body);

        let incoming = r#"[ Alty|Bunnie whispers, "héllo world" to you. ]"#;
        let (parsed_in, range_in) = parse_whisper_line_with_range(incoming).unwrap();
        assert!(!parsed_in.outgoing);
        assert_eq!(&incoming[range_in], parsed_in.body);

        let quoted = r#"[ You whisper "She said "go to him" to me." to Moridin . ]"#;
        let (parsed_q, range_q) = parse_whisper_line_with_range(quoted).unwrap();
        assert_eq!(&quoted[range_q], parsed_q.body);

        let no_suffix = r#"[ Alty|Bunnie whispers, ":smiles ✨" ]"#;
        let (parsed_ns, range_ns) = parse_whisper_line_with_range(no_suffix).unwrap();
        assert_eq!(&no_suffix[range_ns], parsed_ns.body);
    }

    #[test]
    fn rewrite_you_say_line_formats_simple_and_piped_names() {
        let line = parse_chat_line("<font color='myspeech'>You say, \"Hello world!\"</font>");
        let rewritten = rewrite_you_say_line(&line, "Bentlay|Karthorn").unwrap();
        assert_eq!(rewritten.to_plain_text(), "Bentlay Karthorn: Hello world!");
        assert_eq!(rewritten.spans.len(), 2);
        assert!(matches!(
            &rewritten.spans[0],
            ChatSpan::Text { text, style }
                if text == "Bentlay Karthorn"
                    && style.color.as_deref() == Some("myspeech")
                    && style.link.as_deref() == Some("name://Bentlay|Karthorn")
        ));
        assert!(matches!(
            &rewritten.spans[1],
            ChatSpan::Text { text, style }
                if text == ": Hello world!"
                    && style.color.as_deref() == Some("myspeech")
                    && style.link.is_none()
        ));
    }

    #[test]
    fn rewrite_you_say_line_preserves_formatting_links_and_images() {
        let formatted = parse_chat_line(
            "<font color='myspeech'>You say, \"<b>Bold</b> and <i>italic</i> <a href='https://example.com'>site</a> furc://vinca/\"</font>",
        );
        let out = rewrite_you_say_line(&formatted, "Aureus").unwrap();
        assert_eq!(
            out.to_plain_text(),
            "Aureus: Bold and italic site furc://vinca/"
        );
        assert!(matches!(
            &out.spans[1],
            ChatSpan::Text { text, style } if text == ": " && style.color.as_deref() == Some("myspeech")
        ));
        assert!(out.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style } if text == "Bold" && style.bold
        )));
        assert!(out.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style } if text == "italic" && style.italic
        )));
        assert!(out.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style } if text == "site" && style.link.as_deref() == Some("https://example.com")
        )));
        assert!(out.spans.iter().any(|s| matches!(
            s,
            ChatSpan::Text { text, style } if text == "furc://vinca/" && style.link.as_deref() == Some("furc://vinca/")
        )));

        let with_start_img = parse_chat_line(
            "<font color='myspeech'>You say, \"<img src='fsh://system.fsh:1' alt=':)' /> hi <img src='fsh://system.fsh:2' alt=';)' />\"</font>",
        );
        let out_img = rewrite_you_say_line(&with_start_img, "Aureus").unwrap();
        assert_eq!(out_img.to_plain_text(), "Aureus: [:)] hi [;)]");
        assert!(matches!(&out_img.spans[2], ChatSpan::Image { alt: Some(alt), .. } if alt == ":)"));
        assert!(matches!(&out_img.spans[4], ChatSpan::Image { alt: Some(alt), .. } if alt == ";)"));
    }

    #[test]
    fn rewrite_you_say_line_handles_quotes_utf8_and_empty_body() {
        let quoted =
            parse_chat_line("<font color='myspeech'>You say, \"She said \"hi\" to me.\"</font>");
        assert_eq!(
            rewrite_you_say_line(&quoted, "Aureus")
                .unwrap()
                .to_plain_text(),
            "Aureus: She said \"hi\" to me."
        );

        let utf8 = parse_chat_line("<font color='myspeech'>You say, \"🦊 café\"</font>");
        assert_eq!(
            rewrite_you_say_line(&utf8, "Aureus")
                .unwrap()
                .to_plain_text(),
            "Aureus: 🦊 café"
        );

        let empty = parse_chat_line("<font color='myspeech'>You say, \"\"</font>");
        assert_eq!(
            rewrite_you_say_line(&empty, "Aureus")
                .unwrap()
                .to_plain_text(),
            "Aureus: "
        );
    }

    #[test]
    fn rewrite_you_say_line_ignores_non_matching_lines_and_unknown_name() {
        let myspeech = parse_chat_line("<font color='myspeech'>You say, \"hi\"</font>");
        assert!(rewrite_you_say_line(&myspeech, "").is_none());
        assert!(rewrite_you_say_line(&myspeech, "   ").is_none());
        assert!(rewrite_you_say_line(&myspeech, "Unknown").is_none());
        assert!(rewrite_you_say_line(&myspeech, "unknown").is_none());

        let other = parse_chat_line(
            "<font color='speech'><name shortname='bob'>Bob</name>: You say, \"hi\"</font>",
        );
        assert!(rewrite_you_say_line(&other, "Aureus").is_none());

        let emit = parse_chat_line("<font color='emit'>You say, \"hi\"</font>");
        assert!(rewrite_you_say_line(&emit, "Aureus").is_none());

        let plain = parse_chat_line("You say, \"hi\"");
        assert!(rewrite_you_say_line(&plain, "Aureus").is_none());

        let whisper = parse_chat_line(
            "<font color='whisper'>[ You whisper \"hi\" to <name shortname='bob'>Bob</name>. ]</font>",
        );
        assert!(rewrite_you_say_line(&whisper, "Aureus").is_none());

        let unclosed = parse_chat_line("<font color='myspeech'>You say, \"hi</font>");
        assert!(rewrite_you_say_line(&unclosed, "Aureus").is_none());
    }
}
