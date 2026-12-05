//! Serialized Lexical JSON <-> Markdown conversion, URL sanitization, and auto-linking.
use nsh_core::prelude::*;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::OnceLock;

const FORMAT_BOLD: u64 = 1;
const FORMAT_ITALIC: u64 = 2;
const FORMAT_STRIKETHROUGH: u64 = 4;
const FORMAT_UNDERLINE: u64 = 8;
const FORMAT_CODE: u64 = 16;

fn has_scheme_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^[a-z][a-z0-9+.-]*:").unwrap())
}

fn host_with_port_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(?:localhost|[a-z0-9-]+(?:\.[a-z0-9-]+)+):\d{1,5}(?:[/?#]|$)").unwrap()
    })
}

fn url_matcher_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?:https?://(?:www\.)?|www\.)[-a-zA-Z0-9@:%._+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b[-a-zA-Z0-9()@:%_+.~#?&/=]*").unwrap()
    })
}

fn email_matcher_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b[a-zA-Z0-9._%+-]+@[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)+\b").unwrap()
    })
}

fn with_default_scheme(url: &str) -> String {
    if has_scheme_re().is_match(url) && !host_with_port_re().is_match(url) {
        url.to_owned()
    } else {
        format!("https://{url}")
    }
}

fn parse_safe_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let candidate = with_default_scheme(trimmed);
    let colon = candidate.find(':')?;
    let scheme = candidate[..colon].to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" => {
            let rest = candidate.get(colon + 1..)?;
            let after_slashes = rest.strip_prefix("//")?;
            let host = after_slashes.split(['/', '?', '#']).next().unwrap_or("");
            if host.is_empty() || host.starts_with('.') || host.ends_with('.') {
                return None;
            }
            Some(candidate)
        }
        "mailto" => {
            let addr = candidate.get(colon + 1..)?;
            if addr.contains('@') && !addr.starts_with('@') && !addr.ends_with('@') {
                Some(candidate)
            } else {
                None
            }
        }
        "tel" => {
            let num = candidate.get(colon + 1..)?;
            if !num.is_empty() && num.chars().any(|c| c.is_ascii_digit()) {
                Some(candidate)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn sanitize_url(url: &str) -> String {
    parse_safe_url(url).unwrap_or_else(|| "about:blank".to_owned())
}

pub fn validate_url(url: &str) -> bool {
    parse_safe_url(url).is_some()
}

pub fn empty_editor_state_json() -> String {
    json!({
        "root": {
            "children": [{
                "children": [],
                "direction": null,
                "format": "",
                "indent": 0,
                "type": "paragraph",
                "version": 1
            }],
            "direction": null,
            "format": "",
            "indent": 0,
            "type": "root",
            "version": 1
        }
    })
    .to_string()
}

fn text_node(text: &str, format: u64) -> Value {
    json!({
        "detail": 0,
        "format": format,
        "mode": "normal",
        "style": "",
        "text": text,
        "type": "text",
        "version": 1
    })
}

fn link_node(url: &str, children: Vec<Value>) -> Value {
    json!({
        "children": children,
        "direction": "ltr",
        "format": "",
        "indent": 0,
        "rel": "noopener noreferrer",
        "target": "_blank",
        "title": null,
        "type": "link",
        "url": sanitize_url(url),
        "version": 1
    })
}

fn parse_inline_nodes(input: &str) -> Vec<Value> {
    let mut nodes = Vec::new();
    let mut plain = String::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    let flush_plain = |plain: &mut String, nodes: &mut Vec<Value>| {
        if !plain.is_empty() {
            nodes.push(text_node(plain, 0));
            plain.clear();
        }
    };

    while i < bytes.len() {
        let rest = &input[i..];

        // Markdown link: [label](url)
        if rest.starts_with('[')
            && let Some(close_bracket) = rest[1..].find(']')
        {
            let after_bracket = &rest[1 + close_bracket + 1..];
            if after_bracket.starts_with('(')
                && let Some(close_paren) = after_bracket[1..].find(')')
            {
                let label = &rest[1..1 + close_bracket];
                let url = &after_bracket[1..1 + close_paren];
                flush_plain(&mut plain, &mut nodes);
                nodes.push(link_node(url, vec![text_node(label, 0)]));
                i += 1 + close_bracket + 1 + 1 + close_paren + 1;
                continue;
            }
        }

        // Underline: <u>...</u>
        if rest.starts_with("<u>")
            && let Some(end) = rest[3..].find("</u>")
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[3..3 + end], FORMAT_UNDERLINE));
            i += 3 + end + 4;
            continue;
        }

        // Bold: **...**
        if rest.starts_with("**")
            && let Some(end) = rest[2..].find("**")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[2..2 + end], FORMAT_BOLD));
            i += 2 + end + 2;
            continue;
        }

        // Strikethrough: ~~...~~
        if rest.starts_with("~~")
            && let Some(end) = rest[2..].find("~~")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[2..2 + end], FORMAT_STRIKETHROUGH));
            i += 2 + end + 2;
            continue;
        }

        // Inline code: `...`
        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[1..1 + end], FORMAT_CODE));
            i += 1 + end + 1;
            continue;
        }

        // Italic: *...*
        if rest.starts_with('*')
            && !rest.starts_with("**")
            && let Some(end) = rest[1..].find('*')
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[1..1 + end], FORMAT_ITALIC));
            i += 1 + end + 1;
            continue;
        }

        let ch = rest.chars().next().unwrap();
        plain.push(ch);
        i += ch.len_utf8();
    }

    flush_plain(&mut plain, &mut nodes);
    nodes
}

pub fn markdown_to_editor_state_json(markdown: &str) -> String {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut blocks: Vec<Value> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Fenced code block
        if let Some(fence_rest) = trimmed.strip_prefix("```") {
            let lang = fence_rest.trim();
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            let code_text = code_lines.join("\n");
            let mut obj = Map::new();
            obj.insert("type".into(), json!("code"));
            obj.insert("language".into(), json!(if lang.is_empty() { Value::Null } else { json!(lang) }));
            obj.insert("children".into(), json!([text_node(&code_text, 0)]));
            obj.insert("direction".into(), json!("ltr"));
            obj.insert("format".into(), json!(""));
            obj.insert("indent".into(), json!(0));
            obj.insert("version".into(), json!(1));
            blocks.push(Value::Object(obj));
            continue;
        }

        // Horizontal rule
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            blocks.push(json!({
                "type": "horizontalrule",
                "version": 1
            }));
            i += 1;
            continue;
        }

        // Heading (# .. ###)
        if let Some((tag, content)) = parse_heading_line(trimmed) {
            blocks.push(json!({
                "children": parse_inline_nodes(content),
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "tag": tag,
                "type": "heading",
                "version": 1
            }));
            i += 1;
            continue;
        }

        // Blockquote
        if trimmed.starts_with("> ") || trimmed == ">" {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix("> ") {
                    quote_lines.push(rest);
                } else if t == ">" {
                    quote_lines.push("");
                } else {
                    break;
                }
                i += 1;
            }
            let joined = quote_lines.join("\n");
            blocks.push(json!({
                "children": parse_inline_nodes(&joined),
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "type": "quote",
                "version": 1
            }));
            continue;
        }

        // Unordered list
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let mut items = Vec::new();
            let mut value_idx = 1;
            while i < lines.len() {
                let t = lines[i].trim();
                let item_text = t.strip_prefix("- ").or_else(|| t.strip_prefix("* "));
                let Some(content) = item_text else { break };
                items.push(json!({
                    "children": parse_inline_nodes(content),
                    "direction": "ltr",
                    "format": "",
                    "indent": 0,
                    "type": "listitem",
                    "value": value_idx,
                    "version": 1
                }));
                value_idx += 1;
                i += 1;
            }
            blocks.push(json!({
                "children": items,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "listType": "bullet",
                "start": 1,
                "tag": "ul",
                "type": "list",
                "version": 1
            }));
            continue;
        }

        // Ordered list
        if parse_ordered_item(trimmed).is_some() {
            let mut items = Vec::new();
            let mut value_idx = 1;
            while i < lines.len() {
                let t = lines[i].trim();
                let Some(content) = parse_ordered_item(t) else {
                    break;
                };
                items.push(json!({
                    "children": parse_inline_nodes(content),
                    "direction": "ltr",
                    "format": "",
                    "indent": 0,
                    "type": "listitem",
                    "value": value_idx,
                    "version": 1
                }));
                value_idx += 1;
                i += 1;
            }
            blocks.push(json!({
                "children": items,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "listType": "number",
                "start": 1,
                "tag": "ol",
                "type": "list",
                "version": 1
            }));
            continue;
        }

        // Paragraph
        blocks.push(json!({
            "children": parse_inline_nodes(line),
            "direction": "ltr",
            "format": "",
            "indent": 0,
            "type": "paragraph",
            "version": 1
        }));
        i += 1;
    }

    if blocks.is_empty() {
        return empty_editor_state_json();
    }

    json!({
        "root": {
            "children": blocks,
            "direction": "ltr",
            "format": "",
            "indent": 0,
            "type": "root",
            "version": 1
        }
    })
    .to_string()
}

fn parse_heading_line(line: &str) -> Option<(&'static str, &str)> {
    if let Some(rest) = line.strip_prefix("### ") {
        Some(("h3", rest))
    } else if let Some(rest) = line.strip_prefix("## ") {
        Some(("h2", rest))
    } else if let Some(rest) = line.strip_prefix("# ") {
        Some(("h1", rest))
    } else {
        None
    }
}

fn parse_ordered_item(line: &str) -> Option<&str> {
    let dot = line.find(". ")?;
    if dot > 0 && line[..dot].chars().all(|c| c.is_ascii_digit()) {
        Some(&line[dot + 2..])
    } else {
        None
    }
}

fn serialize_inline(node: &Value) -> String {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "text" => {
            let text = node.get("text").and_then(Value::as_str).unwrap_or("");
            let fmt = node.get("format").and_then(Value::as_u64).unwrap_or(0);
            if text.is_empty() {
                return String::new();
            }
            let mut out = text.to_owned();
            if fmt & FORMAT_CODE != 0 {
                out = format!("`{out}`");
            }
            if fmt & FORMAT_BOLD != 0 {
                out = format!("**{out}**");
            }
            if fmt & FORMAT_ITALIC != 0 {
                out = format!("*{out}*");
            }
            if fmt & FORMAT_STRIKETHROUGH != 0 {
                out = format!("~~{out}~~");
            }
            if fmt & FORMAT_UNDERLINE != 0 {
                out = format!("<u>{out}</u>");
            }
            out
        }
        "linebreak" => "\n".to_owned(),
        "link" | "autolink" => {
            let url = node.get("url").and_then(Value::as_str).unwrap_or("");
            let safe = sanitize_url(url);
            let label = serialize_children_inline(node);
            if label.is_empty() {
                format!("[{safe}]({safe})")
            } else {
                format!("[{label}]({safe})")
            }
        }
        _ => serialize_children_inline(node),
    }
}

fn serialize_children_inline(node: &Value) -> String {
    node.get("children")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(serialize_inline).collect::<Vec<_>>().join(""))
        .unwrap_or_default()
}

fn serialize_plain_text(node: &Value) -> String {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "text" => node
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        "linebreak" => "\n".to_owned(),
        _ => node
            .get("children")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(serialize_plain_text).collect::<Vec<_>>().join(""))
            .unwrap_or_default(),
    }
}

pub fn editor_state_json_to_markdown_strict(editor_state_json: &str) -> Result<String, String> {
    let val: Value = serde_json::from_str(editor_state_json)
        .map_err(|err| format!("Invalid serialized editor state JSON: {err}"))?;
    let root = val
        .get("root")
        .ok_or_else(|| "Editor state JSON is missing `root`".to_owned())?;
    if root.get("type").and_then(Value::as_str) != Some("root") {
        return Err("Editor state `root.type` must be `root`".to_owned());
    }
    let children = root
        .get("children")
        .and_then(Value::as_array)
        .ok_or_else(|| "Editor state `root.children` must be an array".to_owned())?;

    let mut blocks = Vec::new();
    for child in children {
        let kind = child.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "heading" => {
                let prefix = match child.get("tag").and_then(Value::as_str).unwrap_or("h1") {
                    "h1" => "#",
                    "h2" => "##",
                    "h3" => "###",
                    "h4" => "####",
                    "h5" => "#####",
                    _ => "######",
                };
                blocks.push(format!("{prefix} {}", serialize_children_inline(child)));
            }
            "quote" => {
                let body = serialize_children_inline(child);
                let quoted = body
                    .lines()
                    .map(|l| format!("> {l}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                blocks.push(quoted);
            }
            "code" => {
                let lang = child
                    .get("language")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let code = serialize_plain_text(child);
                blocks.push(format!("```{lang}\n{code}\n```"));
            }
            "list" => {
                let ordered = child.get("listType").and_then(Value::as_str) == Some("number");
                let start = child.get("start").and_then(Value::as_u64).unwrap_or(1);
                let items = child
                    .get("children")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .enumerate()
                            .map(|(idx, item)| {
                                let content = serialize_children_inline(item);
                                if ordered {
                                    format!("{}. {content}", start + idx as u64)
                                } else {
                                    format!("- {content}")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                blocks.push(items);
            }
            "horizontalrule" => blocks.push("---".to_owned()),
            _ => {
                let text = serialize_children_inline(child);
                if !text.is_empty() || children.len() == 1 {
                    blocks.push(text);
                }
            }
        }
    }
    Ok(blocks.join("\n\n"))
}

pub fn editor_state_json_to_plain_text(editor_state_json: &str) -> Result<String, String> {
    let val: Value = serde_json::from_str(editor_state_json)
        .map_err(|err| format!("Invalid serialized editor state JSON: {err}"))?;
    let children = val
        .get("root")
        .and_then(|r| r.get("children"))
        .and_then(Value::as_array)
        .ok_or_else(|| "Editor state JSON is missing `root.children`".to_owned())?;
    Ok(children
        .iter()
        .map(serialize_plain_text)
        .collect::<Vec<_>>()
        .join("\n"))
}

/// Convert bare URLs and email addresses outside fenced code blocks, inline code,
/// and existing Markdown links into sanitized Markdown links.
pub fn auto_link_markdown(markdown: &str) -> (String, Vec<String>) {
    let mut out_lines = Vec::new();
    let mut detected = Vec::new();
    let mut in_code_fence = false;

    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            out_lines.push(line.to_owned());
            continue;
        }
        if in_code_fence {
            out_lines.push(line.to_owned());
            continue;
        }
        let (linked, mut line_urls) = auto_link_line(line);
        detected.append(&mut line_urls);
        out_lines.push(linked);
    }

    (out_lines.join("\n"), detected)
}

fn auto_link_line(line: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(line.len());
    let mut urls = Vec::new();
    let mut i = 0;

    while i < line.len() {
        let rest = &line[i..];

        // Preserve existing Markdown links [label](url)
        if rest.starts_with('[')
            && let Some(cb) = rest[1..].find(']')
            && rest[1 + cb + 1..].starts_with('(')
            && let Some(cp) = rest[1 + cb + 2..].find(')')
        {
            let end = 1 + cb + 2 + cp + 1;
            out.push_str(&rest[..end]);
            i += end;
            continue;
        }

        // Preserve inline code spans `...`
        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
        {
            let span_end = 1 + end + 1;
            out.push_str(&rest[..span_end]);
            i += span_end;
            continue;
        }

        // Find the next protected marker (`[` or `` ` ``) so we only scan plain segments
        let seg_end = rest.find(['[', '`']).unwrap_or(rest.len());
        let segment = if seg_end == 0 {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            continue;
        } else {
            &rest[..seg_end]
        };

        let (linked_seg, mut seg_urls) = linkify_plain_segment(segment);
        urls.append(&mut seg_urls);
        out.push_str(&linked_seg);
        i += seg_end;
    }

    (out, urls)
}

fn linkify_plain_segment(segment: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(segment.len());
    let mut urls = Vec::new();
    let mut cursor = 0;

    while cursor < segment.len() {
        let slice = &segment[cursor..];
        let url_m = url_matcher_re().find(slice);
        let email_m = email_matcher_re().find(slice);

        let next = match (url_m, email_m) {
            (Some(u), Some(e)) => {
                if u.start() <= e.start() {
                    Some((u, false))
                } else {
                    Some((e, true))
                }
            }
            (Some(u), None) => Some((u, false)),
            (None, Some(e)) => Some((e, true)),
            (None, None) => None,
        };

        let Some((m, is_email)) = next else {
            out.push_str(slice);
            break;
        };

        out.push_str(&slice[..m.start()]);
        let raw = m.as_str();
        let href = if is_email {
            format!("mailto:{raw}")
        } else {
            sanitize_url(raw)
        };
        if validate_url(&href) {
            out.push_str(&format!("[{raw}]({href})"));
            urls.push(href);
        } else {
            out.push_str(raw);
        }
        cursor += m.end();
    }

    (out, urls)
}

pub fn decode_initial_markdown(raw: Option<&str>) -> String {
    let Some(s) = raw else {
        return String::new();
    };
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with('{')
        && let Ok(md) = editor_state_json_to_markdown_strict(trimmed)
    {
        return md;
    }
    s.to_owned()
}

#[module]
pub struct RichTextFunctions;

#[module(flat)]
impl RichTextFunctions {
    pub fn markdown_to_editor_state_json(markdown: String) -> String {
        markdown_to_editor_state_json(&markdown)
    }

    pub fn editor_state_json_to_markdown(editor_state_json: String) -> String {
        editor_state_json_to_markdown_strict(&editor_state_json).unwrap_or_default()
    }

    pub fn sanitize_url(url: String) -> String {
        sanitize_url(&url)
    }

    pub fn validate_url(url: String) -> bool {
        validate_url(&url)
    }
}
